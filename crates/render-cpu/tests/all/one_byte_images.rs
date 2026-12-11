//! A one-byte image draws the pixels its four-byte twin draws (ISO 32000-2 §8.9.5's samples, held
//! as `pdf_render::SampleLayout` states, ADR 6453).
//!
//! The twin is built with `SampleLayout::grey_sample` and `SampleLayout::coverage_sample`, the one
//! statement of what a one-byte sample stands for, and each placement below reaches one of the
//! oracle's three readers of a sample: the bilinear pattern a smoothed image is drawn with,
//! §10.7.4's pixel centres an unsmoothed one is drawn by, and the area average a reduced one is
//! drawn from (ADR 0025).

#![expect(
    clippy::expect_used,
    clippy::arithmetic_side_effects,
    reason = "test code: a rasteriser that refuses one of these scenes should fail loudly, and the \
              arithmetic builds samples of grids this file sizes, under a hundred a side"
)]

use std::sync::Arc;

use pdf_render::{
    BlendMode, Command, DisplayList, Image, Raster, Rasterizer, SampleAlpha, SampleLayout, Size,
    TargetSpec, Transform,
};
use render_cpu::CpuRasterizer;

const GENEROUS: u64 = 1 << 30;

const PAGE: Size = Size {
    width: 160.0,
    height: 130.0,
};

/// Where the images are drawn: magnified past a pixel a sample, so `/Interpolate` decides between
/// the bilinear pattern and the pixel centres; reduced to under half a sample a pixel each way, so
/// the area average makes the samples drawn; and turned, so the centres are no grid's.
const PLACEMENTS: [Transform; 3] = [
    Transform::new(150.0, 0.0, 0.0, 120.0, 3.5, 2.25),
    Transform::new(23.0, 0.0, 0.0, 19.0, 101.25, 40.5),
    Transform::new(60.0, 25.0, -20.0, 50.0, 70.0, 10.0),
];

/// Samples on a grid wider than tall, odd each way, so no block of the reduction is square.
const GRID: (u32, u32) = (61, 47);

fn one_byte(layout: SampleLayout, interpolate: bool, byte: impl Fn(u32, u32) -> u8) -> Image {
    let (width, height) = GRID;
    let data: Vec<u8> = (0..height)
        .flat_map(|y| (0..width).map(move |x| (x, y)))
        .map(|(x, y)| byte(x, y))
        .collect();
    Image {
        width,
        height,
        data: data.into(),
        layout,
        interpolate,
        // A grey image's alpha is its rectangle and a stencil's its painted areas: §11.6.4.2's
        // shape either way.
        sample_alpha: SampleAlpha::Shape,
    }
}

/// Every level, in an order that puts unlike levels side by side.
fn grey(interpolate: bool) -> Image {
    one_byte(SampleLayout::Grey, interpolate, |x, y| {
        u8::try_from((x * 37 + y * 11) % 256).unwrap_or(0)
    })
}

/// A stencil's whole and empty coverage, with the fractions a reduction of one makes between them.
fn coverage(paint: [u8; 4], interpolate: bool) -> Image {
    one_byte(
        SampleLayout::Coverage { paint },
        interpolate,
        |x, y| match (x + 2 * y) % 7 {
            0 | 3 => 0,
            1 | 2 | 5 => 255,
            4 => 96,
            _ => 1,
        },
    )
}

/// The four-byte image `image` stands for.
fn twin(image: &Image) -> Image {
    let data: Vec<u8> = match image.layout {
        SampleLayout::Rgba => image.data.to_vec(),
        SampleLayout::Grey => image
            .data
            .iter()
            .flat_map(|&level| SampleLayout::grey_sample(level))
            .collect(),
        SampleLayout::Coverage { paint } => image
            .data
            .iter()
            .flat_map(|&covered| SampleLayout::coverage_sample(paint, covered))
            .collect(),
    };
    Image {
        data: data.into(),
        layout: SampleLayout::Rgba,
        ..image.clone()
    }
}

fn drawn(images: &[(Image, Transform)]) -> Raster {
    let mut list = DisplayList::new(PAGE);
    for (image, transform) in images {
        list.push(Command::Image {
            image: image.clone().into(),
            transform: *transform,
            alpha: 0.75,
            clip: None,
            mask: None,
            blend: BlendMode::Normal,
        });
    }
    let target = TargetSpec::for_page(&list, 1.0, GENEROUS).expect("a valid target");
    CpuRasterizer::new()
        .rasterize(&list, target)
        .expect("an image of either layout is supported")
}

/// Asserts that `image` and its twin draw the same pixels at every placement, through the drawn
/// page and through [`render_cpu::unsmoothed_on_device`], which print-job's writer places.
fn draws_as_its_twin(image: &Image, what: &str) {
    let four = twin(image);
    for transform in PLACEMENTS {
        assert_eq!(
            drawn(&[(image.clone(), transform)]).data,
            drawn(&[(four.clone(), transform)]).data,
            "{what} under {transform:?} draws what its four-byte twin draws"
        );
        let page = Transform::IDENTITY;
        let extent = (160, 130);
        assert_eq!(
            render_cpu::unsmoothed_on_device(image, transform, page, extent),
            render_cpu::unsmoothed_on_device(&four, transform, page, extent),
            "{what} under {transform:?} takes its twin's samples at the pixel centres"
        );
    }
}

#[test]
fn a_grey_image_draws_as_its_four_byte_twin() {
    for interpolate in [false, true] {
        draws_as_its_twin(&grey(interpolate), "a grey image");
    }
}

#[test]
fn a_stencils_coverage_draws_as_its_four_byte_twin() {
    // An opaque paint, the case every stencil's fill is; and one at a fraction of opacity, where
    // the coverage scales an alpha that is not 255 already.
    for paint in [[200, 30, 90, 255], [10, 140, 250, 128]] {
        for interpolate in [false, true] {
            draws_as_its_twin(&coverage(paint, interpolate), "a stencil's coverage");
        }
    }
}

/// One coverage plane painted in two colours is two images: the reduction of the first is not
/// served to the second, which is the layout's place in `reduced_images`' key.
#[test]
fn a_coverage_shared_by_two_paints_reduces_to_each_paint() {
    let red = coverage([255, 0, 0, 255], true);
    let blue = Image {
        layout: SampleLayout::Coverage {
            paint: [0, 0, 255, 255],
        },
        data: Arc::clone(&red.data),
        ..red.clone()
    };
    let reduced = PLACEMENTS[1];
    let beside = Transform {
        f: reduced.f + 40.0,
        ..reduced
    };
    assert_eq!(
        drawn(&[(red.clone(), reduced), (blue.clone(), beside)]).data,
        drawn(&[(twin(&red), reduced), (twin(&blue), beside)]).data,
        "the second paint's reduction is its own, not the first's served again"
    );
}
