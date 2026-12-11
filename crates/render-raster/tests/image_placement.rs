//! An image's first row of samples lands at the top of the unit square, on the two device
//! backends.
//!
//! ISO 32000-2 §8.9.4 fixes the correspondence between image space and user space:
//!
//! > The correspondence between image space and user space is constant: the unit square of user
//! > space, bounded by user coordinates (0, 0) and (1, 1), corresponds to the boundary of the image
//! > in image space (see "Figure 50 -Mapping the source image"). Following the normal convention for
//! > user space, the coordinate (0, 0) is at the lower-left corner of this square, corresponding to
//! > coordinates (0, h ) in image space.
//!
//! and the printed standard states the matrix as `[1⁄w 0 0 -1⁄h 0 1]`, whose negative `d` is the
//! flip: image row 0 is user y = 1, the square's *top*. `doc/md/` carries that matrix without its
//! minus sign, a loss of the conversion rather than a reading, so the PDF is quoted here for it.
//!
//! `render-cpu/tests/all/image_placement.rs` holds the processor to this; this file holds the
//! default device (`render-raster`) and vello's comparison backend to the same four quadrants. A
//! mirrored mapping is invisible at one scale and in one axis
//! (`doc/traps/pixels-and-rasterisers.md` trap 2), so each placement is drawn at three scales,
//! once upright and once turned a quarter.
//!
//! Run against the defect before believing it: compose a y flip onto `placement` in
//! `render-raster/src/scene/images.rs` and the first assertion names the swapped rows.

#![expect(
    clippy::expect_used,
    reason = "test code: a backend that cannot draw four samples onto a small page is exactly \
              the failure this file exists to report, and it reports it by name"
)]
#![expect(
    clippy::print_stdout,
    reason = "test code: an arm omitted for want of a device says so on the test's output"
)]
#![expect(
    clippy::arithmetic_side_effects,
    reason = "test code: the arithmetic is on literal page dimensions that cannot overflow"
)]
#![expect(
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    reason = "the casts are page coordinates under 200, in range by construction"
)]

#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;

use pdf_render::{
    BlendMode, Command, DisplayList, Image, Point, Raster, Rasterizer, Size, TargetSpec, Transform,
};
use render_raster::QuorraRasterizer;

/// A budget no scene here comes near.
const GENEROUS: u64 = 1 << 30;

/// The page's side, in points.
const PAGE: f32 = 100.0;

const RED: [u8; 4] = [255, 0, 0, 255];
const GREEN: [u8; 4] = [0, 255, 0, 255];
const BLUE: [u8; 4] = [0, 0, 255, 255];
const YELLOW: [u8; 4] = [255, 255, 0, 255];

/// Each sample is magnified to a quarter of the page without interpolation, so a sample read
/// away from the quadrant edges is the sample's own colour up to the device's rounding.
const TOLERANCE: i32 = 12;

/// A drawing backend, named for its failure messages.
type Backend = (
    &'static str,
    Box<dyn FnMut(&DisplayList, TargetSpec) -> Raster>,
);

/// Two rows of two samples, in §8.9.4's order: red and green are row 0, blue and yellow row 1.
fn quadrants() -> Image {
    let mut data = Vec::with_capacity(16);
    for sample in [RED, GREEN, BLUE, YELLOW] {
        data.extend_from_slice(&sample);
    }
    Image {
        width: 2,
        height: 2,
        data: data.into(),
        // §8.9.5.3's default: four flat rectangles, so a placement error moves an edge rather
        // than shading it.
        interpolate: false,
        sample_alpha: pdf_render::SampleAlpha::Shape,
        layout: pdf_render::SampleLayout::Rgba,
    }
}

fn image_page(transform: Transform) -> DisplayList {
    let mut list = DisplayList::new(Size::new(PAGE, PAGE));
    list.push(Command::Image {
        image: quadrants().into(),
        transform,
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    list
}

fn at_page_point(raster: &Raster, page: Point, scale: f32) -> [u8; 4] {
    let x = (page.x * scale) as u32;
    // Device rows count down from the page's top edge.
    let y = ((PAGE - page.y) * scale) as u32;
    assert!(x < raster.width && y < raster.height, "inside the raster");
    let index = ((y as usize) * (raster.width as usize) + (x as usize)) * 4;
    let p = &raster.data[index..index + 4];
    [p[0], p[1], p[2], p[3]]
}

fn assert_close(what: &str, actual: [u8; 4], wanted: [u8; 4]) {
    let far = actual
        .iter()
        .zip(wanted.iter())
        .any(|(a, b)| (i32::from(*a) - i32::from(*b)).abs() > TOLERANCE);
    assert!(!far, "{what}: got {actual:?}, expected {wanted:?}");
}

/// The device backends this machine can bring up, each once (the reason is
/// `singular_transform.rs`'s `backends`): an arm with no device is omitted with its reason
/// printed, because a machine without an adapter cannot answer the question.
fn backends() -> Vec<Backend> {
    let mut backends: Vec<Backend> = Vec::new();
    gpu_lock_hook::install();
    match QuorraRasterizer::new_headless() {
        Ok(mut raster) => backends.push((
            "raster",
            Box::new(move |list, target| raster.rasterize(list, target).expect("a raster raster")),
        )),
        Err(why) => println!("  omitted: raster has no device here ({why})"),
    }
    match gpu_lock::HeldDevice::bring_up("vello-device", render_gpu::GpuRasterizer::new_headless) {
        Ok(mut gpu) => backends.push((
            "vello",
            Box::new(move |list, target| {
                gpu.device()
                    .rasterize(list, target)
                    .expect("a vello raster")
            }),
        )),
        Err(why) => println!("  omitted: vello has no device here ({why})"),
    }
    backends
}

/// The image fills the page upright, so row 0 is the page's upper half; and turned a quarter
/// counter-clockwise about the page's centre, row 0 is the page's left half, read from the top
/// down — the image's first column lies along the page's bottom edge.
#[test]
fn the_first_row_of_an_image_lands_at_the_top_of_the_unit_square() {
    let upright = Transform::scale(PAGE, PAGE);
    // Unit square → page, then a quarter turn about the page's centre: (u, v) ↦ (P − P·v, P·u).
    let turned = Transform::new(0.0, PAGE, -PAGE, 0.0, PAGE, 0.0);
    let placements = [
        (
            "upright",
            upright,
            [
                (Point::new(25.0, 75.0), RED, "row 0, column 0"),
                (Point::new(75.0, 75.0), GREEN, "row 0, column 1"),
                (Point::new(25.0, 25.0), BLUE, "row 1, column 0"),
                (Point::new(75.0, 25.0), YELLOW, "row 1, column 1"),
            ],
        ),
        (
            "turned",
            turned,
            [
                (Point::new(25.0, 25.0), RED, "row 0, column 0"),
                (Point::new(25.0, 75.0), GREEN, "row 0, column 1"),
                (Point::new(75.0, 25.0), BLUE, "row 1, column 0"),
                (Point::new(75.0, 75.0), YELLOW, "row 1, column 1"),
            ],
        ),
    ];
    for (backend, mut draw) in backends() {
        for (placement, transform, samples) in &placements {
            let list = image_page(*transform);
            for scale in [1.0f32, 2.0, 0.5] {
                let target = TargetSpec::for_page(&list, scale, GENEROUS).expect("valid target");
                let raster = draw(&list, target);
                for (point, wanted, name) in samples {
                    assert_close(
                        &format!("{backend}, {placement}, {name} at scale {scale}"),
                        at_page_point(&raster, *point, scale),
                        *wanted,
                    );
                }
            }
        }
    }
}
