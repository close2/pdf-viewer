//! A page drawn for paper, converted into the press its output intent describes.
//!
//! ISO 32000-2 §14.11.5's Table 401 names the direction a print takes through an output intent's
//! profile:
//!
//! > The output transformation uses the profile's "from CIE" information (BToA in ICC
//! > terminology); the "to CIE" (AToB) information may optionally be used to remap source colour
//! > values to some other destination colour space, such as for screen preview or hardcopy
//! > proofing.
//!
//! The screen takes the second direction (ADR 0272). This module is the first: a page this
//! program has drawn — the RGB raster every window already prints from — becomes the four
//! colourants of the intent's `/DestOutputProfile` through that profile's own `B2A` table,
//! [`Profile::to_device`]. It is what a print spool that carries CMYK is filled with (RFC 0009
//! sections 2.6 and 2.8, ADR 3909).
//!
//! # What the conversion is, and what it costs
//!
//! Each pixel is an sRGB colour, because sRGB is the CIE-based definition this processor gives
//! its device spaces (§10.3.2, ADR 0009) and the page's composite is in it. It reaches the
//! profile connection space by the same route a `DeviceRGB` mark painted into a press takes
//! (`crate::colour::to_cmyk`), and leaves it by the table the intent in force selects.
//!
//! **What does not survive is written down, because it is the route's cost and not an
//! oversight**: a colour the document stated in the press's own `DeviceCMYK` reaches this module
//! as RGB, so the black a producer separated into `K` alone comes back as whatever four inks the
//! table answers for that RGB. §8.6.5.7 names the loss — "the conversion from 4 components to 3
//! and back to 4, a process that loses critical colour information" — and the only construction
//! that avoids it draws the page in the press's space from the first mark, which the renderer's
//! output is not. ADR 3909 prices that as the step after this one.
//!
//! **The intent is one for the whole page.** A composite raster no longer knows which object
//! stated which intent, so the caller passes the one the print is made under; Table 51's initial
//! `RelativeColorimetric` with compensation ([`Rendering::compensating`]) is what a print that
//! states none uses, and it is §11.4.7's choice for the page group's conversion as well.

use std::collections::HashMap;
use std::sync::Arc;

use pdf_render::Color;

use crate::colour::srgb_to_xyz_d50;
use crate::icc::{Profile, Rendering};

/// Why a profile cannot be a print's press.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum NotAPress {
    /// The profile's colour space is not four colourants.
    #[error("the output intent's profile has {0} component(s), and a CMYK press has four")]
    Components(usize),
    /// The profile carries no `B2A` table this crate evaluates.
    #[error("the output intent's profile carries no \"from CIE\" (BToA) table this program reads")]
    NoBToA,
}

/// Why a raster could not be converted.
#[derive(Debug, Clone, Copy, PartialEq, Eq, thiserror::Error)]
pub enum RasterShape {
    /// The pixel data is not four bytes for each of `width × height` pixels.
    #[error("a {width} × {height} raster holds {held} byte(s), not four a pixel")]
    Length {
        /// The raster's width in pixels.
        width: u32,
        /// The raster's height in pixels.
        height: u32,
        /// How many bytes it holds.
        held: usize,
    },
}

/// One output intent's profile under one intent: the conversion a print spools through.
#[derive(Debug, Clone)]
pub struct PrintConversion {
    /// The intent's `/DestOutputProfile`.
    profile: Arc<Profile>,
    /// Which of its `B2A` tables, and whether black point compensation applies.
    rendering: Rendering,
}

impl PrintConversion {
    /// The conversion into `profile` under `rendering`.
    ///
    /// # Errors
    ///
    /// [`NotAPress::Components`] for a profile of other than four components, and
    /// [`NotAPress::NoBToA`] for one with no `B2A` table, since §14.11.5's output transformation
    /// is that table and nothing else stands in for it.
    pub fn new(profile: Arc<Profile>, rendering: Rendering) -> Result<Self, NotAPress> {
        if profile.channels() != 4 {
            return Err(NotAPress::Components(profile.channels()));
        }
        if !profile.is_bidirectional() {
            return Err(NotAPress::NoBToA);
        }
        Ok(Self { profile, rendering })
    }

    /// The intent the conversion runs under.
    #[must_use]
    pub fn rendering(&self) -> Rendering {
        self.rendering
    }

    /// The profile the spool's colourants are stated in.
    #[must_use]
    pub fn profile(&self) -> &Arc<Profile> {
        &self.profile
    }

    /// The press colourants of one sRGB colour, each in `0.0..=1.0`.
    #[must_use]
    pub fn cmyk_of(&self, rgb: [f32; 3]) -> [f32; 4] {
        let xyz = srgb_to_xyz_d50(Color::rgb(rgb[0], rgb[1], rgb[2]));
        let Some(device) = self.profile.to_device(xyz, self.rendering) else {
            // `new` admitted only a profile `is_bidirectional` vouches for, and that is exactly
            // the condition `to_device` answers on; unreachable, and paper rather than a guess.
            return [0.0; 4];
        };
        [
            device[0].clamp(0.0, 1.0),
            device[1].clamp(0.0, 1.0),
            device[2].clamp(0.0, 1.0),
            device[3].clamp(0.0, 1.0),
        ]
    }

    /// A drawn page, straight-alpha RGBA eight bits a channel, as eight-bit CMYK.
    ///
    /// Where a pixel is not opaque it is laid on the sheet first: alpha is the share of the
    /// pixel the page covers, and what it does not cover is paper, which is white in sRGB and
    /// no ink at all in the press.
    ///
    /// **Each distinct colour is converted once.** A table lookup per pixel is the whole cost
    /// of this function, and a page is mostly a few colours over a large white field; a
    /// 300 dpi A4 page is 8.7 million pixels, and the conversion of each through the profile's
    /// interpolation is what the map saves. The map is the cost: up to one entry a distinct
    /// colour, which a photograph can make a few million (ADR 3909 has the figures).
    ///
    /// # Errors
    ///
    /// [`RasterShape::Length`] where `rgba` is not four bytes a pixel.
    pub fn separate(&self, rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, RasterShape> {
        check_shape(rgba, width, height)?;
        let mut converted: HashMap<[u8; 3], [u8; 4]> = HashMap::new();
        let mut out = Vec::with_capacity(rgba.len());
        for pixel in rgba.as_chunks::<4>().0 {
            let rgb = on_paper(*pixel);
            let cmyk = *converted.entry(rgb).or_insert_with(|| {
                let unit = rgb.map(|channel| f32::from(channel) / 255.0);
                self.cmyk_of(unit).map(to_byte)
            });
            out.extend_from_slice(&cmyk);
        }
        Ok(out)
    }
}

/// A drawn page, straight-alpha RGBA eight bits a channel, laid over white paper as three bytes
/// a pixel: what a spool in `DeviceRGB` carries, by the same compositing [`PrintConversion::separate`]
/// performs before it converts.
///
/// # Errors
///
/// [`RasterShape::Length`] where `rgba` is not four bytes a pixel.
pub fn rgb_on_paper(rgba: &[u8], width: u32, height: u32) -> Result<Vec<u8>, RasterShape> {
    check_shape(rgba, width, height)?;
    let mut out = Vec::with_capacity((rgba.len() / 4).saturating_mul(3));
    for pixel in rgba.as_chunks::<4>().0 {
        out.extend_from_slice(&on_paper(*pixel));
    }
    Ok(out)
}

/// Whether `rgba` is four bytes for each of `width × height` pixels.
fn check_shape(rgba: &[u8], width: u32, height: u32) -> Result<(), RasterShape> {
    let pixels = usize::try_from(u64::from(width).saturating_mul(u64::from(height))).ok();
    if pixels.and_then(|pixels| pixels.checked_mul(4)) == Some(rgba.len()) {
        Ok(())
    } else {
        Err(RasterShape::Length {
            width,
            height,
            held: rgba.len(),
        })
    }
}

/// A straight-alpha pixel laid over white paper, rounded to the nearest byte.
fn on_paper(pixel: [u8; 4]) -> [u8; 3] {
    let alpha = u32::from(pixel[3]);
    let paper = 255_u32.saturating_sub(alpha).saturating_mul(255);
    [pixel[0], pixel[1], pixel[2]].map(|channel| {
        // The largest sum is 255 × 255 + 127, so the division lands in a byte.
        let sum = u32::from(channel)
            .saturating_mul(alpha)
            .saturating_add(paper)
            .saturating_add(127);
        u8::try_from(sum / 255).unwrap_or(u8::MAX)
    })
}

/// A unit colourant as the nearest byte.
fn to_byte(value: f32) -> u8 {
    // `cmyk_of` clamps to the unit interval, so the product is in `0.0..=255.0` and the cast
    // neither truncates nor wraps.
    #[expect(
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss,
        reason = "a value in 0.0..=255.0, rounded first"
    )]
    let byte = (value * 255.0).round() as u8;
    byte
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::icc::fixtures::{black_only_clut, complement_clut, mft2_tag, profile_of};

    /// A press whose `B2A1` is `complement_clut`: cyan, magenta and yellow are one minus the
    /// encoded X, Y and Z, and black is zero. Its `A2B1` is there because a profile is read
    /// with a "to CIE" table; this module never evaluates it.
    fn complement_press() -> Arc<Profile> {
        Arc::new(
            Profile::parse(&profile_of(
                *b"CMYK",
                *b"XYZ ",
                2,
                &[
                    (*b"A2B1", mft2_tag(4, 3, &black_only_clut())),
                    (*b"B2A1", mft2_tag(3, 4, &complement_clut())),
                ],
            ))
            .expect("the fixture parses"),
        )
    }

    /// sRGB white through the press's `B2A1`, worked by hand.
    ///
    /// White's linear sRGB is (1, 1, 1), so its D50 XYZ is each row of the sRGB matrix summed:
    /// X = 0.436 035 2 + 0.385 068 1 + 0.143 066 6 = 0.964 169 9, Y = 0.222 481 3 + 0.716 877 6 +
    /// 0.060 610 2 = 0.999 969 1, Z = 0.013 927 + 0.097 091 3 + 0.714 099 4 = 0.825 117 7. ICC.1's
    /// sixteen-bit XYZ encoding (ISO 15076-1 section 6.3.4.3) puts 1.0 at 0x8000 of 0xFFFF, so the
    /// table's input is each times 32 768 / 65 535 = 0.500 007 6: (0.482 092, 0.499 992,
    /// 0.412 565). The table is affine — one minus each input on the three chromatic inks and
    /// no black — so interpolation is exact and the answer is (0.517 908, 0.500 008, 0.587 435,
    /// 0). Black point compensation is off, so nothing moves the input first.
    #[test]
    fn srgb_white_reaches_the_press_by_its_btoa_table() {
        let conversion = PrintConversion::new(complement_press(), Rendering::without_black_point())
            .expect("a four-component press with a B2A1");
        let cmyk = conversion.cmyk_of([1.0, 1.0, 1.0]);
        let expected = [0.517_908, 0.500_008, 0.587_435, 0.0];
        for (got, want) in cmyk.iter().zip(expected) {
            assert!((got - want).abs() < 2e-4, "{cmyk:?} against {expected:?}");
        }
    }

    /// sRGB black is XYZ zero, the table's first corner: full cyan, magenta and yellow and no
    /// black, as bytes; a transparent pixel is paper, which is white; and a half-covered black
    /// pixel is the mid grey it makes on the sheet.
    #[test]
    fn a_raster_is_separated_pixel_by_pixel_over_paper() {
        let conversion = PrintConversion::new(complement_press(), Rendering::without_black_point())
            .expect("a press");
        let raster = [0, 0, 0, 255, 9, 9, 9, 0, 255, 255, 255, 255];
        let cmyk = conversion.separate(&raster, 3, 1).expect("three pixels");
        assert_eq!(&cmyk[0..4], &[255, 255, 255, 0]);
        // White, by the hand-worked figures above: 0.517 908 × 255 = 132.07, 0.587 435 × 255 =
        // 149.80; magenta's 127.502 sits on a rounding edge and is not asserted.
        for white in [&cmyk[4..8], &cmyk[8..12]] {
            assert_eq!((white[0], white[2], white[3]), (132, 150, 0), "{cmyk:?}");
        }
        assert_eq!(on_paper([0, 0, 0, 128]), [127, 127, 127]);
    }

    /// The raster's shape is checked before a byte is read.
    #[test]
    fn a_raster_of_the_wrong_length_is_refused_by_its_shape() {
        let conversion = PrintConversion::new(complement_press(), Rendering::without_black_point())
            .expect("a press");
        assert_eq!(
            conversion.separate(&[0; 7], 2, 1),
            Err(RasterShape::Length {
                width: 2,
                height: 1,
                held: 7
            })
        );
    }

    /// What the map of distinct colours buys on a 300 dpi A4 page through a real press: a page
    /// of three flat colours, and a page of a million distinct ones, each separated once with the
    /// map and the flat page once colour by colour without it.
    /// `cargo test --release -p pdf-colour --lib -- --ignored --nocapture separation_cost`.
    #[test]
    // not a gate: a timing, which a process shared with the other tests cannot state; ADR 3909
    // records its figures
    #[ignore = "a timing probe: run alone, in release, by hand"]
    #[expect(
        clippy::print_stdout,
        reason = "a probe whose entire output is a measurement"
    )]
    fn separation_cost() {
        let press = Arc::new(
            Profile::parse(include_bytes!(concat!(
                env!("CARGO_MANIFEST_DIR"),
                "/../../data/icc/GRACoL2006_Coated1v2.icc"
            )))
            .expect("the press parses"),
        );
        let conversion = PrintConversion::new(press, Rendering::compensating()).expect("a press");
        let (width, height) = (2480_u32, 3508_u32);
        let pixels = usize::try_from(width * height).expect("fits");
        let flat: Vec<u8> = (0..pixels)
            .flat_map(|index| match index % 3 {
                0 => [255, 255, 255, 255],
                1 => [200, 30, 30, 255],
                _ => [20, 20, 120, 255],
            })
            .collect();
        let varied: Vec<u8> = (0..pixels)
            .flat_map(|index| {
                let index = u32::try_from(index % (1 << 20)).expect("fits");
                let [a, b, c, _] = index.to_le_bytes();
                [a, b, c.wrapping_mul(16), 255]
            })
            .collect();
        for (name, page) in [("three colours", &flat), ("a million colours", &varied)] {
            let started = std::time::Instant::now();
            let _ = conversion.separate(page, width, height).expect("shaped");
            println!(
                "{name}: {:.3} s with the map",
                started.elapsed().as_secs_f64()
            );
        }
        let started = std::time::Instant::now();
        for pixel in flat.as_chunks::<4>().0 {
            let rgb = on_paper(*pixel).map(|channel| f32::from(channel) / 255.0);
            std::hint::black_box(conversion.cmyk_of(rgb));
        }
        println!(
            "three colours: {:.3} s pixel by pixel",
            started.elapsed().as_secs_f64()
        );
    }

    /// A profile that is not a press, or a press with no `B2A`, is refused by name.
    #[test]
    fn a_profile_with_no_btoa_is_not_a_press() {
        let one_way = Profile::parse(&profile_of(
            *b"CMYK",
            *b"XYZ ",
            2,
            &[(*b"A2B1", mft2_tag(4, 3, &black_only_clut()))],
        ))
        .expect("parses");
        assert_eq!(
            PrintConversion::new(Arc::new(one_way), Rendering::compensating()).err(),
            Some(NotAPress::NoBToA)
        );
    }
}
