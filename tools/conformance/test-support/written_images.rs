//! An image `pdf-model` writes one byte a sample, and the four-byte twin it stands for; the
//! backends' tests share them so that each draws the same two rasters (ADR 6605).
//!
//! Two image `XObject`s, decoded by `pdf_model::image::decode_parts` as a page's `Do` decodes them:
//! an eight-bit `DeviceGray` image, whose levels ISO 32000-2 §8.6.4.2 makes greys and which is
//! therefore written as `SampleLayout::Grey`, and a one-bit stencil mask, which §8.9.6.2 paints in
//! the current colour and which is therefore written as `SampleLayout::Coverage` under it. Neither
//! is built by hand: the layout is the decoder's choice, and [`written`] fails if it chose four
//! bytes. [`twin`] is the same raster expanded by `rgba_samples`, the layout's one statement of the
//! four bytes a sample stands for (ADR 6453), so a backend that draws an image and its twin
//! differently is reading the layout wrongly.
//!
//! Included by `#[path]`; it names `pdf_render`, `pdf_syntax` and `pdf_model`.

#![allow(
    dead_code,
    reason = "each including test uses the part it needs, and a #[path] module is compiled per crate"
)]
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::arithmetic_side_effects,
    reason = "test code over grids its callers size: a fixture that does not open or decode, or a \
              layout the decoder did not choose, should fail loudly; `allow` rather than `expect` \
              because the including crates' lint sets differ"
)]

use std::sync::Arc;

use pdf_model::colour::Conversion;
use pdf_model::image::{MaskCache, Picture, decode_parts};
use pdf_render::{Color, Image, SampleLayout};
use pdf_syntax::{Dictionary, Document, ObjectId};

/// The current colour the stencil is painted in: no channel at either end, so its coverage's
/// paint is a colour rather than black or white.
pub(crate) const PAINT: Color = Color::rgb(0.8, 0.12, 0.35);

/// `count` bytes beginning with 0 and 255, so a coverage meets nothing and its paint whole and a
/// grey meets black and white, and varying byte by byte after them.
fn bytes(count: u32) -> Vec<u8> {
    (0..count)
        .map(|index| match index {
            0 => 0,
            1 => u8::MAX,
            _ => u8::try_from((index * 53 + 11) % 256).expect("under 256"),
        })
        .collect()
}

/// A file whose objects 3 and 4 are an eight-bit `DeviceGray` image and a one-bit stencil mask,
/// each `width` × `height`; a stencil's row is padded to a whole byte (§8.9.5.2).
fn file(width: u32, height: u32) -> Document {
    let grey = bytes(width * height);
    let stencil = bytes(width.div_ceil(8) * height);
    let images: [(&str, &[u8]); 2] = [
        ("/ColorSpace /DeviceGray /BitsPerComponent 8", &grey),
        ("/ImageMask true /BitsPerComponent 1", &stencil),
    ];
    let mut file = b"%PDF-1.7\n".to_vec();
    let mut offsets = vec![file.len()];
    file.extend_from_slice(b"1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n");
    offsets.push(file.len());
    file.extend_from_slice(b"2 0 obj\n<< /Type /Pages /Kids [] /Count 0 >>\nendobj\n");
    for (number, (entries, data)) in (3..).zip(images) {
        offsets.push(file.len());
        file.extend_from_slice(
            format!(
                "{number} 0 obj\n<< /Type /XObject /Subtype /Image /Width {width} /Height {height} \
                 {entries} /Length {} >>\nstream\n",
                data.len()
            )
            .as_bytes(),
        );
        file.extend_from_slice(data);
        file.extend_from_slice(b"\nendstream\nendobj\n");
    }
    let xref = file.len();
    let size = offsets.len() + 1;
    file.extend_from_slice(format!("xref\n0 {size}\n0000000000 65535 f \n").as_bytes());
    for offset in &offsets {
        file.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    file.extend_from_slice(
        format!("trailer\n<< /Size {size} /Root 1 0 R >>\nstartxref\n{xref}\n%%EOF\n").as_bytes(),
    );
    Document::open(file).expect("the fixture opens")
}

/// The grey image and the stencil of [`file`], `width` × `height`, decoded as a `Do` decodes them
/// with the stencil painted in [`PAINT`]: `(grey, coverage)`, each in the one-byte layout its
/// clause allows, which this checks rather than assumes.
pub(crate) fn written(width: u32, height: u32) -> (Image, Image) {
    let document = file(width, height);
    let decoded = |number: u32| {
        let object = document.get(ObjectId::new(number, 0));
        let stream = object.as_stream().expect("an image stream");
        let mut masks = MaskCache::default();
        let parts = decode_parts(
            &document,
            stream,
            &Dictionary::new(),
            PAINT,
            &Conversion::device(),
            &mut masks,
        )
        .expect("the image decodes");
        match parts.picture {
            Picture::Complete(image) => image,
            Picture::Masked { .. } => panic!("object {number} states no mask to place"),
        }
    };
    let grey = decoded(3);
    assert_eq!(
        grey.layout,
        SampleLayout::Grey,
        "an eight-bit DeviceGray image is written one byte a sample"
    );
    let coverage = decoded(4);
    assert!(
        matches!(coverage.layout, SampleLayout::Coverage { .. }),
        "a stencil is written as its coverage, not {:?}",
        coverage.layout
    );
    (grey, coverage)
}

/// `image` as its layout states it, four bytes a sample.
pub(crate) fn twin(image: &Image) -> Image {
    Image {
        data: Arc::new(image.rgba_samples().into_owned()),
        layout: SampleLayout::Rgba,
        ..image.clone()
    }
}
