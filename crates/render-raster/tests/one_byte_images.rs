//! An image held one byte a sample draws on the device as its four-byte twin does, to the byte.
//!
//! `pdf_render::SampleLayout` states what a one-byte sample stands for — a grey level `[g, g, g,
//! 255]`, a stencil's coverage its paint with the alpha scaled (ADR 6453) — and the twin is the
//! image those statements expand to. Both are drawn by the same device, so any difference is this
//! lane's reading of the layout and nothing of the driver's: the twin's texture is what a correct
//! reading must sample, byte for byte, under either sampler and through the device's own area
//! average (ADR 6549).

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: a machine without a device to draw on is the failure this file reports, \
              and the products are over grids this file sized itself"
)]

#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;
#[path = "../../../tools/conformance/test-support/written_images.rs"]
mod written_images;

use std::sync::Arc;

use pdf_render::{
    BlendMode, Command, DisplayList, Image, ImageSource, Medium, Rasterizer as _, SampleAlpha,
    SampleLayout, Size, TargetSpec, Transform,
};
use render_raster::QuorraRasterizer;

fn backend() -> QuorraRasterizer {
    gpu_lock_hook::install();
    let backend = QuorraRasterizer::new_headless()
        .expect("real adapter")
        .with_medium(Medium::NONE);
    eprintln!("one-byte images: {}", backend.adapter_description());
    backend
}

/// A page of 200 × 200 holding `images`, each under its own placement.
fn page(images: &[(&Image, Transform)]) -> DisplayList {
    let mut list = DisplayList::new(Size::new(200.0, 200.0));
    for (image, transform) in images {
        list.push(Command::Image {
            image: ImageSource::Decoded((*image).clone()),
            transform: *transform,
            alpha: 1.0,
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
    }
    list
}

/// `width` × `height` bytes beginning with 0 and 255, so a coverage meets transparent black and
/// its paint whole, and varying sample by sample after them.
fn held(width: u32, height: u32) -> Arc<Vec<u8>> {
    Arc::new(
        (0..width * height)
            .map(|index| match index {
                0 => 0,
                1 => u8::MAX,
                _ => u8::try_from((index * 53 + 11) % 256).expect("under 256"),
            })
            .collect(),
    )
}

fn one_byte(width: u32, height: u32, data: &Arc<Vec<u8>>, layout: SampleLayout) -> Image {
    Image {
        width,
        height,
        data: Arc::clone(data),
        layout,
        interpolate: false,
        sample_alpha: SampleAlpha::Shape,
    }
}

/// The image `layout`'s own statement expands `image` to.
fn twin(image: &Image) -> Image {
    Image {
        data: Arc::new(image.rgba_samples().into_owned()),
        layout: SampleLayout::Rgba,
        ..image.clone()
    }
}

/// Grey, and a coverage under a paint whose alpha is partial, beside their twins: magnified under
/// both samplers (nearest, and `/Interpolate`'s linear filter through the hardware sampler), and
/// reduced past the device's area average, at two scales.
#[test]
fn a_one_byte_image_draws_as_its_twin() {
    let mut backend = backend();
    let magnified = Transform::scale(120.0, 80.0).then(Transform::translate(40.0, 60.0));
    let reduced = Transform::scale(30.0, 26.0).then(Transform::translate(10.0, 10.0));
    for layout in [
        SampleLayout::Grey,
        SampleLayout::Coverage {
            paint: [200, 30, 90, 180],
        },
    ] {
        for (width, height, interpolate, transform) in [
            (5, 4, false, magnified),
            (5, 4, true, magnified),
            (300, 260, false, reduced),
        ] {
            let image = Image {
                interpolate,
                ..one_byte(width, height, &held(width, height), layout)
            };
            let wanted_image = twin(&image);
            for scale in [1.0, 2.0] {
                let what = format!(
                    "{layout:?} {width}x{height}, interpolate {interpolate}, at scale {scale}"
                );
                let wanted_page = page(&[(&wanted_image, transform)]);
                let target = TargetSpec::for_page(&wanted_page, scale, 1 << 24).expect("target");
                let wanted = backend
                    .rasterize(&wanted_page, target)
                    .expect("the device draws the twin");
                let drawn = backend
                    .rasterize(&page(&[(&image, transform)]), target)
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
                let comparison = raster_compare::compare(&wanted, &drawn).expect("same size");
                assert_eq!(
                    comparison.max_error, 0,
                    "{what}: the one-byte image drew up to {} levels from its twin",
                    comparison.max_error
                );
            }
        }
    }
}

/// **An image `pdf-model` wrote one byte a sample draws on the device as its twin does** (ADR
/// 6605): the decoder's own `Grey` raster of a `DeviceGray` image and `Coverage` of a stencil
/// mask, rather than layouts built by hand, magnified under both samplers and reduced past the
/// device's area average, at two scales.
#[test]
fn a_written_grey_and_coverage_draw_as_their_twins() {
    let mut backend = backend();
    let magnified = Transform::scale(120.0, 80.0).then(Transform::translate(40.0, 60.0));
    let reduced = Transform::scale(30.0, 26.0).then(Transform::translate(10.0, 10.0));
    for (width, height, interpolate, transform) in [
        (5, 4, false, magnified),
        (5, 4, true, magnified),
        (300, 260, false, reduced),
    ] {
        let (grey, coverage) = written_images::written(width, height);
        for written in [grey, coverage] {
            let image = Image {
                interpolate,
                ..written
            };
            let wanted_image = written_images::twin(&image);
            for scale in [1.0, 2.0] {
                let what = format!(
                    "written {:?} {width}x{height}, interpolate {interpolate}, at scale {scale}",
                    image.layout
                );
                let wanted_page = page(&[(&wanted_image, transform)]);
                let target = TargetSpec::for_page(&wanted_page, scale, 1 << 24).expect("target");
                let wanted = backend
                    .rasterize(&wanted_page, target)
                    .expect("the device draws the twin");
                let drawn = backend
                    .rasterize(&page(&[(&image, transform)]), target)
                    .unwrap_or_else(|error| panic!("{what}: {error}"));
                let comparison = raster_compare::compare(&wanted, &drawn).expect("same size");
                assert_eq!(
                    comparison.max_error, 0,
                    "{what}: the written image drew up to {} levels from its twin",
                    comparison.max_error
                );
            }
        }
    }
}

/// **One coverage buffer painted in two colours is two uploads.** A stencil's coverage holds no
/// colour of its own, so two stencils over the same bytes can share their `Arc` — the confined
/// host's decoder interns samples by content — and differ only in the paint their layout carries.
/// An upload keyed by the samples' address and grid alone serves the first paint's texture for
/// the second; the twin page, two buffers of four bytes, is what the page must be.
#[test]
fn one_coverage_buffer_under_two_paints_is_two_uploads() {
    let mut backend = backend();
    let data = held(5, 4);
    let left = Transform::scale(60.0, 48.0).then(Transform::translate(10.0, 20.0));
    let right = Transform::scale(60.0, 48.0).then(Transform::translate(110.0, 20.0));
    let red = one_byte(
        5,
        4,
        &data,
        SampleLayout::Coverage {
            paint: [230, 20, 40, 255],
        },
    );
    let blue = one_byte(
        5,
        4,
        &data,
        SampleLayout::Coverage {
            paint: [10, 60, 220, 160],
        },
    );
    let (red_twin, blue_twin) = (twin(&red), twin(&blue));
    let wanted_page = page(&[(&red_twin, left), (&blue_twin, right)]);
    for scale in [1.0, 2.0] {
        let target = TargetSpec::for_page(&wanted_page, scale, 1 << 24).expect("target");
        let wanted = backend
            .rasterize(&wanted_page, target)
            .expect("the device draws the twins");
        let drawn = backend
            .rasterize(&page(&[(&red, left), (&blue, right)]), target)
            .expect("the device draws the coverages");
        let comparison = raster_compare::compare(&wanted, &drawn).expect("same size");
        assert_eq!(
            comparison.max_error, 0,
            "at scale {scale}, the second paint drew up to {} levels from its twin: one upload \
             served both paints",
            comparison.max_error
        );
    }
}
