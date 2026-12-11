//! An image `pdf-model` wrote one byte a sample draws on the processor as its four-byte twin does
//! (ADR 6605): the decoder's own `Grey` raster of a `DeviceGray` image and `Coverage` of a stencil
//! mask, through the oracle's three readers of a sample — the bilinear pattern a smoothed image is
//! drawn with, §10.7.4's pixel centres an unsmoothed one is drawn by, and the area average a
//! reduced one is drawn from (ADR 0025) — and through `render_cpu::unsmoothed_on_device`, which
//! print-job's writer places.
//!
//! `render-cpu` does not depend on `pdf-model` and `pdf-model`'s tests draw with it, so the
//! processor's test of a written layout is here. The device's is in `render-raster`'s
//! `one_byte_images.rs`, vello's in `render-gpu`'s `headless_gpu.rs` and print-job's in its
//! `read_back.rs`, all over `tools/conformance/test-support/written_images.rs`'s two images.

#![expect(
    clippy::expect_used,
    reason = "test code: a page the processor refuses to draw should fail loudly"
)]

use pdf_render::{
    BlendMode, Command, DisplayList, Image, Raster, Rasterizer as _, Size, TargetSpec, Transform,
};
use render_cpu::CpuRasterizer;

use crate::written_images;

const GENEROUS: u64 = 1 << 30;

/// The page's extent in device pixels at a scale of 1.
const EXTENT: (u32, u32) = (160, 130);

/// Where the images are drawn: magnified past a pixel a sample, reduced to under half a sample a
/// pixel each way, and turned, so the centres are no grid's.
const PLACEMENTS: [Transform; 3] = [
    Transform::new(150.0, 0.0, 0.0, 120.0, 3.5, 2.25),
    Transform::new(23.0, 0.0, 0.0, 19.0, 101.25, 40.5),
    Transform::new(60.0, 25.0, -20.0, 50.0, 70.0, 10.0),
];

fn drawn(image: &Image, transform: Transform) -> Raster {
    let mut list = DisplayList::new(Size::new(160.0, 130.0));
    list.push(Command::Image {
        image: image.clone().into(),
        transform,
        alpha: 0.75,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    let target = TargetSpec::for_page(&list, 1.0, GENEROUS).expect("a valid target");
    CpuRasterizer::new()
        .rasterize(&list, target)
        .expect("an image of either layout is supported")
}

#[test]
fn a_written_grey_and_coverage_draw_as_their_twins_on_the_processor() {
    for (width, height) in [(5, 4), (61, 47)] {
        let (grey, coverage) = written_images::written(width, height);
        for written in [grey, coverage] {
            for interpolate in [false, true] {
                let image = Image {
                    interpolate,
                    ..written.clone()
                };
                let four = written_images::twin(&image);
                for transform in PLACEMENTS {
                    let what = format!(
                        "written {:?} {width}x{height}, interpolate {interpolate}, under \
                         {transform:?}",
                        image.layout
                    );
                    assert_eq!(
                        drawn(&image, transform).data,
                        drawn(&four, transform).data,
                        "{what} draws what its four-byte twin draws"
                    );
                    let page = Transform::IDENTITY;
                    assert_eq!(
                        render_cpu::unsmoothed_on_device(&image, transform, page, EXTENT),
                        render_cpu::unsmoothed_on_device(&four, transform, page, EXTENT),
                        "{what} takes its twin's samples at the pixel centres"
                    );
                }
            }
        }
    }
}
