//! An image `pdf-model` wrote one byte a sample, printed: written into an XPS package and read
//! back as its four-byte twin is, and held to the oracle within a level (ADR 6605).
//!
//! `print-job` holds no document type, so its test over the decoder's own `Grey` raster of a
//! `DeviceGray` image and `Coverage` of a stencil mask is here, beside the other tests that drive it
//! from documents. `tools/conformance/test-support/written_images.rs` decodes the two images, and
//! print-job's `read_back.rs` makes the same statement over layouts built by hand.

#[path = "../../../tools/conformance/test-support/written_images.rs"]
mod written_images;

use pdf_render::{
    BlendMode, Command, DisplayList, Image, ImageSource, Point, Rect, Size, TargetSpec, Transform,
};
use print_job::check;
use print_job::ticket::Ticket;
use print_job::xps::{self, Limits, PageToWrite};

#[test]
fn written_one_byte_images_print_as_their_four_byte_twins() {
    let (grey, coverage) = written_images::written(24, 18);
    let one_byte = [grey, coverage].map(|image| Image {
        interpolate: true,
        ..image
    });
    let twins = one_byte.clone().map(|image| written_images::twin(&image));
    let placed = [
        Transform::new(48.0, 0.0, 0.0, 36.0, 10.0, 20.0),
        Transform::new(48.0, 0.0, 0.0, 36.0, 75.0, 20.0),
    ];
    let page_of = |images: &[Image; 2]| {
        let mut list = DisplayList::new(Size::new(200.0, 100.0));
        list.set_content_clip(Rect::from_corners(
            Point::new(0.0, 0.0),
            Point::new(200.0, 100.0),
        ));
        for (image, transform) in images.iter().zip(placed) {
            list.push(Command::Image {
                image: ImageSource::Decoded(image.clone()),
                transform,
                alpha: 1.0,
                clip: None,
                mask: None,
                blend: BlendMode::Normal,
            });
        }
        list
    };
    let printed = |list: &DisplayList| {
        let target =
            TargetSpec::for_page(list, 150.0 / 72.0, 1 << 26).expect("a small page has a target");
        let written = xps::write(
            &[PageToWrite {
                list,
                target,
                glyphs: &[],
                tiled_fills: &[],
                images: &[],
                colours: &[],
            }],
            &Ticket::default(),
            &xps::Options::default(),
        )
        .expect("the page writes");
        let read = xps::read(&written.package, &Limits::default()).expect("the package reads back");
        let compared = check::read_back(list, &read[0], target).expect("both draw");
        assert!(compared.within_bound(), "{compared:?}");
        read
    };
    let one_byte_read = printed(&page_of(&one_byte));
    let twins_read = printed(&page_of(&twins));
    assert_eq!(
        one_byte_read[0].commands(),
        twins_read[0].commands(),
        "the written images print as their twins do"
    );
}
