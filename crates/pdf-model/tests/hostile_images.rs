//! Images built to make the decoder hold or do far more than their bytes (review 2493).
//!
//! Each case runs alone in a child under a processor-time and a counted memory bound (review
//! 2498's harness C8, ADR 4325).

#![allow(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "fixtures of a few megabytes, built by the test; one that does not build is a broken test"
)]

use std::time::Duration;

use crate::{counting_allocator, hostile_shapes};

use pdf_model::colour::Conversion;
use pdf_model::image::{MaskCache, Picture, decode_parts};
use pdf_render::Color;
use pdf_syntax::{Dictionary, Document, Object, ObjectId};

/// A baseline greyscale JPEG of `width` × `height`, each a multiple of eight, every coefficient
/// zero (ISO/IEC 10918-1 Annex B): one quantisation table, a DC and an AC table each of two
/// two-bit codes, and per block `DC category 0` then `end of block`, four zero bits.
fn grey_jpeg(width: u16, height: u16) -> Vec<u8> {
    let mut out = vec![0xFF, 0xD8];
    out.extend_from_slice(&[0xFF, 0xDB, 0x00, 0x43, 0x00]);
    out.extend_from_slice(&[1u8; 64]);
    out.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
    out.extend_from_slice(&height.to_be_bytes());
    out.extend_from_slice(&width.to_be_bytes());
    out.extend_from_slice(&[1, 1, 0x11, 0x00]);
    for class in [0x00u8, 0x10] {
        out.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x15, class]);
        out.extend_from_slice(&[0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
        out.extend_from_slice(&[0x00, 0x01]);
    }
    out.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00]);
    let blocks = (usize::from(width) / 8) * (usize::from(height) / 8);
    let bits = 4 * blocks;
    out.resize(out.len() + bits / 8, 0x00);
    if bits % 8 != 0 {
        out.push(0x0F);
    }
    out.extend_from_slice(&[0xFF, 0xD9]);
    out
}

/// The frames' long side: a JPEG's dimensions are `u16`s (ISO/IEC 10918-1 B.2.2).
const LONG: u16 = 1 << 15;
/// The frames' short side.
const SHORT: u16 = 16;

/// A document whose object 1 is an image `XObject` stated 16 × 16 over a `LONG` × `SHORT` frame,
/// with an `/SMask` (object 2) stated 16 × 16 over a `SHORT` × `LONG` frame.
fn skewed_pair() -> Document {
    let image = hostile_shapes::stream(
        "/Type /XObject /Subtype /Image /Width 16 /Height 16 /ColorSpace /DeviceGray \
         /BitsPerComponent 8 /Filter /DCTDecode /SMask 2 0 R",
        &grey_jpeg(LONG, SHORT),
    );
    let mask = hostile_shapes::stream(
        "/Type /XObject /Subtype /Image /Width 16 /Height 16 /ColorSpace /DeviceGray \
         /BitsPerComponent 8 /Filter /DCTDecode",
        &grey_jpeg(SHORT, LONG),
    );
    let catalog = b"<< /Type /Catalog /Pages 4 0 R >>".to_vec();
    let pages = b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec();
    Document::open(hostile_shapes::file(&[image, mask, catalog, pages], 3, ""))
        .expect("the fixture opens")
}

/// 2493-Y01: a soft mask whose frame is skewed against its image's is not combined on a grid
/// neither dictionary stated.
///
/// §7.4.8 lets a JPEG state its own dimensions, and §11.6.5.2 maps a soft mask onto its image's
/// unit square whatever its grid. Both dictionaries say 16 × 16, so the ceiling on the finer
/// grid passed; the frames are 2^15 × 16 and 16 × 2^15, whose finer grid is 2^30 samples, 4 GiB
/// combined. The ceiling is asked of the grids the rasters are on now, and a pair past it goes to
/// the device apart (ADR 5655).
#[test]
fn a_mask_skewed_against_its_image_by_their_frames_is_not_combined() {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(60), 256 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let document = skewed_pair();
        let Object::Stream(stream) = document.get(ObjectId {
            number: 1,
            generation: 0,
        }) else {
            panic!("object 1 is the image");
        };
        let parts = decode_parts(
            &document,
            &stream,
            &Dictionary::default(),
            Color::BLACK,
            &Conversion::device(),
            &mut MaskCache::default(),
        )
        .expect("the image decodes");
        assert!(
            matches!(parts.picture, Picture::Masked { .. }),
            "the mask goes to the device beside the image"
        );
    });
    println!(
        "Y01, a skewed pair: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}

/// The Y02 image's side: 2^22 samples.
const SIDE: usize = 2048;

/// A document whose object 1 is a [`SIDE`] × [`SIDE`] sixteen-bit `/Separation` image whose
/// samples spell every value a sample can take, in order, under a tint transform of about four
/// thousand PostScript calculator operators.
fn costly_separation() -> Document {
    let mut data = Vec::with_capacity(SIDE * SIDE * 2);
    for sample in 0..SIDE * SIDE {
        let value = u16::try_from(sample % (1 << 16)).expect("reduced below 2^16");
        data.extend_from_slice(&value.to_be_bytes());
    }
    let program = format!("{{ {}dup dup }}", "dup mul sqrt ".repeat(1300));
    let image = hostile_shapes::stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {SIDE} /Height {SIDE} /BitsPerComponent 16 \
             /ColorSpace [/Separation /A /DeviceRGB 2 0 R]"
        ),
        &data,
    );
    let function = hostile_shapes::stream(
        "/FunctionType 4 /Domain [0 1] /Range [0 1 0 1 0 1]",
        program.as_bytes(),
    );
    let catalog = b"<< /Type /Catalog /Pages 4 0 R >>".to_vec();
    let pages = b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec();
    Document::open(hostile_shapes::file(
        &[image, function, catalog, pages],
        3,
        "",
    ))
    .expect("the fixture opens")
}

/// 2493-Y02: a sixteen-bit one-component image converts each value a sample can take once.
///
/// §8.6.6.4's tint transform is a function of the sample alone, so the conversion of a sample
/// value is fixed for the whole image. A sixteen-bit image had no memo at all and ran the
/// transform once a pixel: 2^22 runs of four thousand operators here, past a minute of
/// processor time. Every one of the 2^16 values has a slot of its own now, so the transform runs
/// at most 65 536 times whatever the image's size (ADR 5656).
#[test]
fn a_sixteen_bit_separation_converts_each_value_once() {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(20), 256 << 20).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    let outcome = hostile_shapes::in_a_child(bounds, || {
        let document = costly_separation();
        let Object::Stream(stream) = document.get(ObjectId {
            number: 1,
            generation: 0,
        }) else {
            panic!("object 1 is the image");
        };
        let parts = decode_parts(
            &document,
            &stream,
            &Dictionary::default(),
            Color::BLACK,
            &Conversion::device(),
            &mut MaskCache::default(),
        )
        .expect("the image decodes");
        assert!(
            matches!(parts.picture, Picture::Complete(_)),
            "the image is drawn whole"
        );
    });
    println!(
        "Y02, a costly sixteen-bit separation: peak {:?} bytes, {:?}",
        outcome.peak, outcome.processor
    );
    outcome.assert_within_bounds();
}
