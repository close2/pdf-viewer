//! What one decode holds before the resident account charges its raster: what
//! `pdf_model::RESIDENT_HEADROOM` keeps room for, measured at a size a test can afford.
//!
//! The account charges a raster once its decode has made it, so the worker's ceiling has to leave
//! room for what a decode holds before that charge (ADR 4485). The headroom states it: the raster,
//! at four bytes a sample, and its mask's plane, at one. Beside them is the filter chain's output,
//! which reaches no further than the grid's own bytes (ADR 5845). Each case below decodes one image
//! in a child under exactly that sum and a mebibyte for the file's own structures, so a decode that
//! holds a second copy of a raster at once is refused an allocation and dies.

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

/// The image's side, in samples: a raster of sixteen mebibytes, large enough that a second copy
/// of it is fifteen times the allowance for the file's own structures.
const SIDE: usize = 2048;

/// What the parse of a four-object file and the decode's own bookkeeping may hold beside the
/// samples.
const STRUCTURES: usize = 1 << 20;

/// A `SIDE` × `SIDE` `DeviceRGB` image, eight bits a component and no filter, as object 1; with
/// `stencil`, an `/ImageMask` of the same grid as object 2, named by its `/Mask` (§8.9.6.3).
fn image_file(stencil: bool) -> Document {
    let mask = if stencil { " /Mask 2 0 R" } else { "" };
    let image = hostile_shapes::stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {SIDE} /Height {SIDE} /ColorSpace /DeviceRGB \
             /BitsPerComponent 8{mask}"
        ),
        &vec![0x80; SIDE * SIDE * 3],
    );
    let marks = hostile_shapes::stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {SIDE} /Height {SIDE} /ImageMask true \
             /BitsPerComponent 1"
        ),
        &vec![0b1010_0110; SIDE * SIDE / 8],
    );
    let catalog = b"<< /Type /Catalog /Pages 4 0 R >>".to_vec();
    let pages = b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec();
    Document::open(hostile_shapes::file(&[image, marks, catalog, pages], 3, ""))
        .expect("the fixture opens")
}

/// A `SIDE` × `SIDE` `DeviceGray` image as object 1, its data a `DCTDecode` frame flat at
/// mid-grey (§7.4.8), and nothing else but the catalogue.
fn jpeg_file() -> Document {
    let image = hostile_shapes::stream(
        &format!(
            "/Type /XObject /Subtype /Image /Width {SIDE} /Height {SIDE} /ColorSpace /DeviceGray \
             /BitsPerComponent 8 /Filter /DCTDecode"
        ),
        &flat_grey_frame(),
    );
    let catalog = b"<< /Type /Catalog /Pages 3 0 R >>".to_vec();
    let pages = b"<< /Type /Pages /Kids [] /Count 0 >>".to_vec();
    Document::open(hostile_shapes::file(&[image, catalog, pages], 2, ""))
        .expect("the fixture opens")
}

/// A baseline ISO/IEC 10918-1 frame of one component, `SIDE` × `SIDE`, every sample 128.
///
/// A quantisation table of ones, the standard luminance DC code lengths — whose category 0, a DC
/// difference of nothing, is the two-bit code `00` — and an AC table whose end of block is `00`
/// too. Every block states a difference of 0 from the one before and ends at once, so the DC
/// coefficient stays the 0 the level shift makes 128, and the scan is four zero bits a block.
fn flat_grey_frame() -> Vec<u8> {
    let side = u16::try_from(SIDE).expect("the side fits a frame header");
    let mut frame = vec![0xFF, 0xD8, 0xFF, 0xDB, 0x00, 0x43, 0x00];
    frame.extend_from_slice(&[1; 64]);
    frame.extend_from_slice(&[0xFF, 0xC0, 0x00, 0x0B, 0x08]);
    frame.extend_from_slice(&side.to_be_bytes());
    frame.extend_from_slice(&side.to_be_bytes());
    frame.extend_from_slice(&[0x01, 0x01, 0x11, 0x00]);
    frame.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x1F, 0x00]);
    frame.extend_from_slice(&[0, 1, 5, 1, 1, 1, 1, 1, 1, 0, 0, 0, 0, 0, 0, 0]);
    frame.extend_from_slice(&[0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11]);
    frame.extend_from_slice(&[0xFF, 0xC4, 0x00, 0x15, 0x10]);
    frame.extend_from_slice(&[0, 2, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0]);
    frame.extend_from_slice(&[0x00, 0x01]);
    frame.extend_from_slice(&[0xFF, 0xDA, 0x00, 0x08, 0x01, 0x01, 0x00, 0x00, 0x3F, 0x00]);
    frame.extend(std::iter::repeat_n(0, SIDE * SIDE / 64 / 2));
    frame.extend_from_slice(&[0xFF, 0xD9]);
    frame
}

/// Decodes object 1 in a child counted from an opened document, under `bound` bytes.
fn decoded_under(document: Document, bound: usize) -> hostile_shapes::Outcome {
    let bounds = hostile_shapes::Bounds::new(Duration::from_secs(60), bound).counted_by(
        counting_allocator::count_from_here,
        counting_allocator::peak,
    );
    hostile_shapes::in_a_child(bounds, move || {
        let stream = match document.get(ObjectId {
            number: 1,
            generation: 0,
        }) {
            Object::Stream(stream) => Some(stream),
            _ => None,
        }
        .expect("object 1 is the image");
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
            matches!(
                &parts.picture,
                Picture::Complete(image)
                    if (image.width as usize, image.height as usize) == (SIDE, SIDE)
            ),
            "the image is drawn whole, its raster on the image's grid"
        );
    })
}

/// A decode holds its raster once: the samples are written where the display list keeps them,
/// rather than made beside that allocation and copied into it (ADR 6349). Held twice, the
/// raster passes the bound by its own sixteen mebibytes.
#[test]
fn a_decode_holds_its_raster_once() {
    let samples = SIDE * SIDE;
    let stated = samples * 4 + samples * 3 + STRUCTURES;
    let outcome = decoded_under(image_file(false), stated);
    println!(
        "{SIDE} x {SIDE} RGB: peak {:?} of {stated} bytes stated",
        outcome.peak
    );
    outcome.assert_within_bounds();
}

/// A `DCTDecode` frame is held once: the buffer the sandbox's answer was read into becomes the
/// image's samples as it is (ADR 6413). Copied into an `Arc<[u8]>`, which cannot take a `Vec`'s
/// allocation over, the frame was held twice, and the copy passes the bound by sixteen mebibytes.
#[test]
fn a_dct_frame_is_held_once() {
    let stated = SIDE * SIDE * 4 + STRUCTURES;
    let outcome = decoded_under(jpeg_file(), stated);
    println!(
        "{SIDE} x {SIDE} DCTDecode grey: peak {:?} of {stated} bytes stated",
        outcome.peak
    );
    outcome.assert_within_bounds();
}

/// An image and its stencil on one grid hold one raster and one plane at once: the stencil is
/// reduced to its plane before the image's samples are made, and multiplied into them where they
/// lie (ADRs 6310, 6349). Decoded after the image and as a raster of its own, the stencil held
/// three rasters at once.
#[test]
fn an_image_and_its_stencil_hold_one_raster_and_one_plane() {
    let samples = SIDE * SIDE;
    let stated = samples * 4 + samples + samples * 3 + samples / 8 + STRUCTURES;
    let outcome = decoded_under(image_file(true), stated);
    println!(
        "{SIDE} x {SIDE} RGB under a stencil: peak {:?} of {stated} bytes stated",
        outcome.peak
    );
    outcome.assert_within_bounds();
}
