//! Samples as a PNG part, and back: the one image writer ADR 4426 point 2 and `Q1835` name.
//!
//! An image leaves this tree as PNG of the samples the oracle decoded, never as the document's
//! own bytes, so that Windows' image decoders, which run outside this tree's confinement, see only
//! bytes this tree wrote (ADR 4421 point 5). The one exception is a person's to ask for, the
//! owner's answer to `Q1835`: [`crate::jpeg`] is the second writer, chosen per image (ADR 4493).
//!
//! A raster with no transparent sample is written as RGB, a third smaller, and read back as RGBA
//! with every alpha 255, which is the same samples. No `pHYs` chunk is written, so a consumer takes
//! the image at 96 dots per inch, one sample per page unit (ECMA-388 section 18.1.3), which is what
//! the writer's `Viewbox` states.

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
    let mut out = Vec::new();
    {
        let mut encoder = png::Encoder::new(&mut out, width, height);
        encoder.set_depth(png::BitDepth::Eight);
        encoder.set_color(if opaque {
            png::ColorType::Rgb
        } else {
            png::ColorType::Rgba
        });
        let mut writer = encoder.write_header().map_err(|error| error.to_string())?;
        if opaque {
            let rgb: Vec<u8> = rgba
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|sample| [sample[0], sample[1], sample[2]])
                .collect();
            writer
                .write_image_data(&rgb)
                .map_err(|error| error.to_string())?;
        } else {
            writer
                .write_image_data(rgba)
                .map_err(|error| error.to_string())?;
        }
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
        _ => return Err("a colour type the writer never uses".to_owned()),
    };
    Ok((frame.width, frame.height, rgba))
}

#[cfg(test)]
mod tests {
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
}
