//! A `DCTDecode` codestream passed through as a JPEG image part, and read back: the second image
//! writer `Q1835`'s answer asked for, opt-in and behind a decode (ADR 4493).
//!
//! **What qualifies is read from the codestream's own markers** ([`facts`]), and only what an XPS
//! consumer reads the same way this tree does passes: ITU-T T.81's sequential and progressive
//! Huffman processes at eight bits, one or three components, and no marker that would have a
//! consumer draw something other than the samples the oracle drew. ECMA-388 section 9.1.5.1 sets
//! the rules the markers are held to:
//!
//! - "Therefore, the use of JPEG CMYK images is NOT RECOMMENDED in `OpenXPS` Documents because
//!   rendering results can differ significantly between implementations" — so a frame of four
//!   components stays PNG;
//! - "Consumers SHOULD support JPEG images that contain ICC-specified APP2 markers" and "MUST
//!   support JPEG images that contain the EXIF-specified APP1 marker and interpret the EXIF color
//!   space correctly" — and the oracle's colour is the PDF dictionary's (ISO 32000-2 §8.9.5), which
//!   neither marker speaks for, so a codestream carrying either stays PNG;
//! - its order of precedence for a resolution — the EXIF tag, the JFIF tag, any other `APPn` tag
//!   the consumer supports, 96 dots per inch — decides the image's own coordinate space, which an
//!   `ImageBrush`'s `Viewbox` is stated in (section 13.4.1). So a frame whose resolution a consumer
//!   could read from a tag this module does not, Photoshop's `APP13`, stays PNG, and every other
//!   frame's `Viewbox` is its grid at the JFIF density, or at 96 dots per inch where no tag states
//!   one ([`Facts::viewbox`]).
//!
//! **What passes is then decoded by `pdf-sandbox`** ([`decode_confined`]) and compared with the
//! oracle's samples, sample for sample: the colour space, a `/Decode` array, a stated
//! `/ColorTransform` and a mask each make the oracle's samples something the bare codestream does
//! not say, and equality is the one test that answers for all of them at once. A consumer of the
//! package then decodes bytes this tree has already decoded once to exactly what it printed.
//!
//! The arithmetic, lossless and hierarchical processes are T.81's too, and section 9.1.5.1 admits
//! them; they stay PNG by choice rather than by a clause, because what a consumer's decoder
//! implements of T.81 is its own and a PNG of the same samples costs no fidelity.

/// What a codestream's markers say, for a frame that may pass through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub(crate) struct Facts {
    /// The frame's samples a line.
    pub(crate) width: u32,
    /// The frame's lines.
    pub(crate) height: u32,
    /// Dots per inch across and down, as section 9.1.5.1's precedence settles them.
    pub(crate) resolution: (f64, f64),
}

impl Facts {
    /// The image's extent in its own coordinate space, which section 13.4.1 measures in 1/96 inch
    /// at the image's resolution: the `Viewbox` that maps the whole frame onto the brush.
    pub(crate) fn viewbox(&self) -> (f64, f64) {
        (
            f64::from(self.width) * 96.0 / self.resolution.0,
            f64::from(self.height) * 96.0 / self.resolution.1,
        )
    }
}

/// Why a codestream's markers keep it PNG.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum MarkersRefused {
    /// The markers do not parse as T.81's syntax, or end before a frame.
    Malformed,
    /// A frame of a coding process other than the sequential and progressive Huffman ones, or of
    /// a precision other than eight bits.
    Process,
    /// A frame of a component count other than one or three; four is CMYK, which section 9.1.5.1
    /// does not recommend.
    Components,
    /// A frame whose height a `DNL` segment states after the first scan.
    DeferredHeight,
    /// An EXIF `APP1`, an ICC `APP2` or a Photoshop `APP13` segment, any of which a consumer may
    /// read a colour space or a resolution from that the oracle did not.
    Tagged,
    /// A JFIF density in units this module does not know, or an aspect ratio other than one with
    /// no units, so that the resolution a consumer takes is not one this writer can state.
    Resolution,
}

/// The facts of `codestream`'s frame, or why it stays PNG.
///
/// A scan of T.81 Annex B's marker segments from `SOI` to `EOI`, entropy-coded data skipped by its
/// own rule (B.1.1.5: a `0xFF` in it is followed by a stuffed zero or a restart marker), bounded by
/// the bytes it is handed.
pub(crate) fn facts(codestream: &[u8]) -> Result<Facts, MarkersRefused> {
    if codestream.get(..2) != Some(&[0xFF, 0xD8]) {
        return Err(MarkersRefused::Malformed);
    }
    let mut at = 2_usize;
    let mut frame: Option<(u32, u32)> = None;
    let mut jfif: Option<(u8, u16, u16)> = None;
    loop {
        // B.1.1.2: any marker may be preceded by fill bytes of `0xFF`.
        while codestream.get(at) == Some(&0xFF)
            && codestream.get(at.saturating_add(1)) == Some(&0xFF)
        {
            at = at.saturating_add(1);
        }
        let (Some(&0xFF), Some(&marker)) =
            (codestream.get(at), codestream.get(at.saturating_add(1)))
        else {
            return Err(MarkersRefused::Malformed);
        };
        at = at.saturating_add(2);
        match marker {
            0xD9 => break,
            // `TEM` and the restart markers stand alone.
            0x01 | 0xD0..=0xD7 => continue,
            _ => {}
        }
        let length = codestream
            .get(at..at.saturating_add(2))
            .map(|bytes| usize::from(u16::from_be_bytes([bytes[0], bytes[1]])))
            .filter(|length| *length >= 2)
            .ok_or(MarkersRefused::Malformed)?;
        let segment = codestream
            .get(at.saturating_add(2)..at.saturating_add(length))
            .ok_or(MarkersRefused::Malformed)?;
        at = at.saturating_add(length);
        match marker {
            0xC0..=0xC2 => {
                let [precision, h0, h1, w0, w1, components, ..] = *segment else {
                    return Err(MarkersRefused::Malformed);
                };
                if precision != 8 {
                    return Err(MarkersRefused::Process);
                }
                if !matches!(components, 1 | 3) {
                    return Err(MarkersRefused::Components);
                }
                let height = u16::from_be_bytes([h0, h1]);
                if height == 0 {
                    return Err(MarkersRefused::DeferredHeight);
                }
                frame = Some((u32::from(u16::from_be_bytes([w0, w1])), u32::from(height)));
            }
            // Every other start-of-frame marker: `C3`, `C5`–`C7`, `C9`–`CB`, `CD`–`CF`.
            0xC3 | 0xC5..=0xC7 | 0xC9..=0xCB | 0xCD..=0xCF => {
                return Err(MarkersRefused::Process);
            }
            0xE0 if segment.starts_with(b"JFIF\0") && jfif.is_none() => {
                let [_, _, _, _, _, _, _, units, x0, x1, y0, y1, ..] = *segment else {
                    return Err(MarkersRefused::Malformed);
                };
                jfif = Some((
                    units,
                    u16::from_be_bytes([x0, x1]),
                    u16::from_be_bytes([y0, y1]),
                ));
            }
            0xE1 if segment.starts_with(b"Exif\0") => return Err(MarkersRefused::Tagged),
            0xE2 if segment.starts_with(b"ICC_PROFILE\0") => return Err(MarkersRefused::Tagged),
            0xED if segment.starts_with(b"Photoshop 3.0\0") => {
                return Err(MarkersRefused::Tagged);
            }
            0xDA => at = after_entropy_coded_data(codestream, at),
            _ => {}
        }
    }
    let (width, height) = frame.ok_or(MarkersRefused::Malformed)?;
    if width == 0 {
        return Err(MarkersRefused::Malformed);
    }
    let resolution = match jfif {
        None => (96.0, 96.0),
        // JFIF's units 0 states an aspect ratio and no resolution, so section 9.1.5.1's
        // precedence falls through to its 96 dots per inch — where the ratio is one.
        Some((0, x, y)) if x == y => (96.0, 96.0),
        Some((1, x, y)) if x > 0 && y > 0 => (f64::from(x), f64::from(y)),
        Some((2, x, y)) if x > 0 && y > 0 => (f64::from(x) * 2.54, f64::from(y) * 2.54),
        Some(_) => return Err(MarkersRefused::Resolution),
    };
    Ok(Facts {
        width,
        height,
        resolution,
    })
}

/// The first byte after a scan's entropy-coded data: the next `0xFF` followed by neither a stuffed
/// zero nor a restart marker (T.81 B.1.1.5), or the end.
fn after_entropy_coded_data(codestream: &[u8], from: usize) -> usize {
    let mut at = from;
    while let Some(offset) = codestream
        .get(at..)
        .and_then(|rest| rest.iter().position(|byte| *byte == 0xFF))
    {
        at = at.saturating_add(offset);
        match codestream.get(at.saturating_add(1)) {
            Some(0x00 | 0xD0..=0xD7 | 0xFF) => at = at.saturating_add(1),
            _ => return at,
        }
    }
    codestream.len()
}

/// Decodes `codestream` through `pdf-sandbox`'s `DCTDecode` route into straight RGBA8, as a
/// consumer with no PDF dictionary reads it: Table 13's `/ColorTransform` left to the codestream.
///
/// # Errors
///
/// The sandbox's words, or a frame of four components, which no qualifying frame is.
pub(crate) fn decode_confined(codestream: &[u8]) -> Result<(u32, u32, Vec<u8>), String> {
    match pdf_sandbox::decode(&pdf_sandbox::Request::Jpeg {
        data: codestream,
        colour_transform: None,
        output: pdf_sandbox::JpegOutput::Raster,
        alone: true,
    }) {
        Ok(pdf_sandbox::Decoded::Jpeg(jpeg)) if jpeg.components != 4 => {
            Ok((jpeg.grid.0, jpeg.grid.1, jpeg.samples))
        }
        Ok(_) => Err("a frame of four components, or an answer that is not a frame".to_owned()),
        Err(error) => Err(error.to_string()),
    }
}

#[cfg(test)]
mod tests {
    use super::{Facts, MarkersRefused, facts};

    /// `SOI`, the given segments, a one-line scan and `EOI`.
    fn stream(segments: &[(u8, &[u8])]) -> Vec<u8> {
        let mut out = vec![0xFF, 0xD8];
        for (marker, body) in segments {
            out.extend_from_slice(&[0xFF, *marker]);
            let length = u16::try_from(body.len().saturating_add(2)).unwrap_or(u16::MAX);
            out.extend_from_slice(&length.to_be_bytes());
            out.extend_from_slice(body);
        }
        out.extend_from_slice(&[0xFF, 0xDA, 0, 2, 0x12, 0xFF, 0x00, 0x34, 0xFF, 0xD0, 0x56]);
        out.extend_from_slice(&[0xFF, 0xD9]);
        out
    }

    const FRAME: (u8, &[u8]) = (
        0xC0,
        &[8, 0, 2, 0, 3, 3, 1, 0x11, 0, 2, 0x11, 1, 3, 0x11, 1],
    );

    #[test]
    fn a_frame_states_its_grid_and_a_jfif_density_its_resolution() {
        assert_eq!(
            facts(&stream(&[FRAME])),
            Ok(Facts {
                width: 3,
                height: 2,
                resolution: (96.0, 96.0)
            })
        );
        let jfif: &[u8] = b"JFIF\0\x01\x02\x01\x00\x48\x01\x2C\0\0";
        let read = facts(&stream(&[(0xE0, jfif), FRAME]));
        assert_eq!(read.map(|facts| facts.resolution), Ok((72.0, 300.0)));
        assert_eq!(read.map(|facts| facts.viewbox()), Ok((4.0, 0.64)));
    }

    #[test]
    fn what_a_consumer_would_read_differently_stays_png() {
        let cmyk: &[u8] = &[
            8, 0, 2, 0, 3, 4, 1, 0x11, 0, 2, 0x11, 0, 3, 0x11, 0, 4, 0x11, 0,
        ];
        assert_eq!(
            facts(&stream(&[(0xC0, cmyk)])),
            Err(MarkersRefused::Components)
        );
        assert_eq!(
            facts(&stream(&[(0xE2, b"ICC_PROFILE\0\x01\x01"), FRAME])),
            Err(MarkersRefused::Tagged)
        );
        assert_eq!(
            facts(&stream(&[(0xE1, b"Exif\0\0"), FRAME])),
            Err(MarkersRefused::Tagged)
        );
        assert_eq!(
            facts(&stream(&[(0xC9, FRAME.1)])),
            Err(MarkersRefused::Process)
        );
        let aspect: &[u8] = b"JFIF\0\x01\x02\x00\x00\x01\x00\x02\0\0";
        assert_eq!(
            facts(&stream(&[(0xE0, aspect), FRAME])),
            Err(MarkersRefused::Resolution)
        );
        assert_eq!(facts(&[0xFF, 0xD8, 0xFF]), Err(MarkersRefused::Malformed));
    }
}
