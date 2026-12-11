//! Samples as a PNG part, and back: the one image writer ADR 4426 point 2 and `Q1835` name.
//!
//! An image leaves this tree as PNG of the samples the oracle decoded, never as the document's
//! own bytes, so that Windows' image decoders, which run outside this tree's confinement, see only
//! bytes this tree wrote (ADR 4421 point 5). The one exception is a person's to ask for, the
//! owner's answer to `Q1835`: [`crate::jpeg`] is the second writer, chosen per image (ADR 4493).
//!
//! A raster with no transparent sample is written as RGB, a third smaller, and read back as RGBA
//! with every alpha 255, which is the same samples. A grey image (`pdf_render::SampleLayout::Grey`)
//! is written as grey, a quarter of its RGBA, and read back as RGBA with three equal channels and
//! every alpha 255, which is the same samples again (ADR 6453). No `pHYs` chunk is written, so a consumer takes
//! the image at 96 dots per inch, one sample per page unit (ECMA-388 section 18.1.3), which is what
//! the writer's `Viewbox` states.

use pdf_render::{Image, SampleLayout};

/// Encodes an image's samples as PNG, as its layout holds them: a grey image as grey, and four
/// bytes a sample as [`encode`] writes them. A stencil's coverage is written as the four bytes
/// each of its samples stands for, since PNG has no paint to scale.
///
/// # Errors
///
/// The encoder's own words, where the buffer is not the image's samples in its layout.
pub(crate) fn encode_image(image: &Image) -> Result<Vec<u8>, String> {
    let Image {
        width,
        height,
        ref data,
        layout,
        ..
    } = *image;
    match layout {
        SampleLayout::Rgba => encode(width, height, data),
        SampleLayout::Grey => written(width, height, png::ColorType::Grayscale, data),
        SampleLayout::Coverage { .. } => encode(width, height, &image.rgba_samples()),
    }
}

/// Encodes straight RGBA8 samples as PNG.
///
/// # Errors
///
/// The encoder's own words, where the buffer is not `width × height × 4` bytes.
pub(crate) fn encode(width: u32, height: u32, rgba: &[u8]) -> Result<Vec<u8>, String> {
    let opaque = rgba
        .as_chunks::<4>()
        .0
        .iter()
        .all(|sample| sample[3] == 255);
    if opaque {
        let rgb: Vec<u8> = rgba
            .as_chunks::<4>()
            .0
            .iter()
            .flat_map(|sample| [sample[0], sample[1], sample[2]])
            .collect();
        written(width, height, png::ColorType::Rgb, &rgb)
    } else {
        written(width, height, png::ColorType::Rgba, rgba)
    }
}

/// `bytes` as one eight-bit PNG of `colour`.
fn written(
    width: u32,
    height: u32,
    colour: png::ColorType,
    bytes: &[u8],
) -> Result<Vec<u8>, String> {
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_color(colour);
        let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
        writer
            .write_image_data(bytes)
            .map_err(|error| error.to_string())?;
        writer.finish().map_err(|error| error.to_string())?;
    }
    Ok(out)
}

/// Decodes a PNG this crate wrote into straight RGBA8, decoding no more than `budget` bytes.
///
/// # Errors
///
/// The decoder's words, a colour type or depth the writer never uses, or a budget exceeded.
pub(crate) fn decode(bytes: &[u8], budget: usize) -> Result<(u32, u32, Vec<u8>), String> {
    let mut decoder =
        png::Decoder::new_with_limits(std::io::Cursor::new(bytes), png::Limits { bytes: budget });
    decoder.set_transformations(png::Transformations::IDENTITY);
    let mut reader = decoder.read_info().map_err(|error| error.to_string())?;
    let size = reader
        .output_buffer_size()
        .ok_or_else(|| "an image too large to decode".to_owned())?;
    let mut buffer = vec![0; size];
    let frame = reader
        .next_frame(&mut buffer)
        .map_err(|error| error.to_string())?;
    if frame.bit_depth != png::BitDepth::Eight {
        return Err("a bit depth the writer never uses".to_owned());
    }
    buffer.truncate(frame.buffer_size());
    let rgba = match frame.color_type {
        png::ColorType::Rgba => buffer,
        png::ColorType::Rgb => buffer
            .as_chunks::<3>()
            .0
            .iter()
            .flat_map(|sample| [sample[0], sample[1], sample[2], 255])
            .collect(),
        png::ColorType::Grayscale => buffer
            .iter()
            .flat_map(|&level| SampleLayout::grey_sample(level))
            .collect(),
        _ => return Err("a colour type the writer never uses".to_owned()),
    };
    Ok((frame.width, frame.height, rgba))
}

#[cfg(test)]
mod tests {
    use pdf_render::{Image, SampleAlpha, SampleLayout};

    #[test]
    fn samples_read_back_as_written_with_and_without_alpha() {
        for alpha in [255, 7] {
            let rgba: Vec<u8> = (0..24_u8)
                .map(|i| if i % 4 == 3 { alpha } else { i })
                .collect();
            let png = super::encode(3, 2, &rgba).unwrap_or_default();
            assert_eq!(super::decode(&png, 1 << 20), Ok((3, 2, rgba)));
        }
    }

    /// A grey image is a grey PNG, and reads back as the four bytes each of its levels stands for;
    /// a stencil's coverage reads back as its paint at each coverage (ADR 6453).
    #[test]
    fn one_byte_samples_read_back_as_the_four_bytes_they_stand_for() {
        let levels: Vec<u8> = (0..6_u8).map(|i| i.saturating_mul(51)).collect();
        let image = |layout| Image {
            width: 3,
            height: 2,
            data: levels.clone().into(),
            layout,
            interpolate: false,
            sample_alpha: SampleAlpha::Shape,
        };
        for layout in [
            SampleLayout::Grey,
            SampleLayout::Coverage {
                paint: [9, 99, 199, 255],
            },
        ] {
            let png = super::encode_image(&image(layout)).unwrap_or_default();
            // The IHDR's colour type, after the signature, the chunk's length and type, and its
            // width, height and depth: grey is 0, RGBA 6.
            let grey = layout == SampleLayout::Grey;
            assert_eq!(png.get(25), Some(&if grey { 0 } else { 6 }));
            let four: Vec<u8> = levels
                .iter()
                .flat_map(|&byte| match layout {
                    SampleLayout::Coverage { paint } => SampleLayout::coverage_sample(paint, byte),
                    _ => SampleLayout::grey_sample(byte),
                })
                .collect();
            assert_eq!(super::decode(&png, 1 << 20), Ok((3, 2, four)));
        }
    }
}
