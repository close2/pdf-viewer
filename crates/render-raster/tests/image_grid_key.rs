//! An uploaded image is reused only where the upload would be the same bytes on the same grid.
//!
//! ISO 32000-2 §8.9.5.1 makes `/Width` and `/Height` part of what an image *is*: the samples are
//! "arranged" on that grid, so one byte string read as 2 × 3 and read as 3 × 2 is two images. The
//! confined host's display-list decoder interns sample bytes by their contents, so two images
//! that decoded to the same bytes arrive sharing one `Arc` whatever their grids — and a cache keyed
//! by the samples' address alone served the first grid's texture for the second (review 2475,
//! finding R03; ADR 4401). The CPU oracle reads the grid beside the bytes on every draw, so it is
//! the reference here.
#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;

use std::sync::Arc;

use pdf_render::{
    BlendMode, Command, DisplayList, Image, ImageSource, Medium, Rasterizer as _, SampleAlpha,
    Size, TargetSpec, Transform,
};
use render_cpu::CpuRasterizer;
use render_raster::QuorraRasterizer;

/// One sample's edge on the page, large enough that every sample has interior pixels.
const CELL: f32 = 10.0;

fn image(width: u32, height: u32, data: &Arc<Vec<u8>>) -> Image {
    Image {
        width,
        height,
        data: Arc::clone(data),
        interpolate: false,
        sample_alpha: SampleAlpha::Shape,
        layout: pdf_render::SampleLayout::Rgba,
    }
}

/// `image` drawn at `CELL` page units per sample, its top-left corner at `(left, 0)`.
fn placed(image: Image, left: f32) -> Command {
    #[expect(
        clippy::cast_precision_loss,
        reason = "a grid of at most three samples is exact in f32"
    )]
    let (width, height) = (image.width as f32 * CELL, image.height as f32 * CELL);
    Command::Image {
        image: ImageSource::Decoded(image),
        // §8.9.4: the unit square, scaled to the image's extent, its top edge on the page's, the
        // first row of samples at the unit square's top.
        transform: Transform::new(width, 0.0, 0.0, height, left, 30.0 - height),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

#[test]
fn one_sample_buffer_on_two_grids_is_two_uploads() {
    // Twenty-four bytes that differ sample by sample, so a grid read wrongly cannot agree by
    // accident: six opaque RGBA samples, each a different colour.
    let bytes: Vec<u8> = (0u8..6)
        .flat_map(|sample| [sample * 40, 255 - sample * 40, sample.wrapping_mul(97), 255])
        .collect();
    let data = Arc::new(bytes);
    let mut list = DisplayList::new(Size {
        width: 70.0,
        height: 30.0,
    });
    list.push(placed(image(2, 3, &data), 0.0));
    list.push(placed(image(3, 2, &data), 40.0));
    let target = TargetSpec::for_page(&list, 1.0, 1 << 20).expect("small target");
    let oracle = CpuRasterizer::new()
        .rasterize(&list, target)
        .expect("the CPU oracle draws the page");
    gpu_lock_hook::install();
    let mut backend = QuorraRasterizer::new_headless()
        .expect("real adapter")
        .with_medium(Medium::NONE);
    eprintln!("image grid key: {}", backend.adapter_description());
    let ours = backend.rasterize(&list, target).expect("the device draws");
    // Each sample's centre pixel, which no edge filtering reaches.
    let row_bytes = ours.width as usize * 4;
    let mut wrong = Vec::new();
    for (left, columns, rows) in [(0u32, 2u32, 3u32), (40, 3, 2)] {
        for row in 0..rows {
            for column in 0..columns {
                // The sample's centre: `CELL` is ten page units, one pixel each at scale one.
                let (x, y) = (left + column * 10 + 5, row * 10 + 5);
                let at = y as usize * row_bytes + x as usize * 4;
                let (cpu, gpu) = (&oracle.data[at..at + 4], &ours.data[at..at + 4]);
                if cpu.iter().zip(gpu).any(|(a, b)| a.abs_diff(*b) > 2) {
                    wrong.push(format!("({x}, {y}): oracle {cpu:?}, device {gpu:?}"));
                }
            }
        }
    }
    assert!(
        wrong.is_empty(),
        "the device drew a sample the oracle did not:\n{}",
        wrong.join("\n")
    );
}
