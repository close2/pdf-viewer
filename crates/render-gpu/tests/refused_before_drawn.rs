//! What this backend refuses, it refuses before it draws, and what it cannot hold it names.
//!
//! Two findings of review 2479 (ADRs 4404 and 4405):
//!
//! - **K06**: `GpuRasterizer::rasterize` rendered every soft mask before `scene::build` asked
//!   `pdf_render::check_group_blit`, so a page past the group-blit bound was drawn on the device,
//!   mask by mask, before the bound refused it. The mask here holds an image whose grid and bytes
//!   disagree, which the scene builder refuses before anything is submitted: a backend that asks
//!   the bound first answers with the bound, and one that builds the mask first answers with the
//!   image.
//! - **K05**: vello places every image of a scene in one atlas of at most 8192 × 8192 texels and
//!   draws nothing of an image the atlas cannot hold, with no word to the caller
//!   (`vello_encoding` 0.9's `resolve_pending_images`). A page that needs such an image is refused
//!   by name here, which sends it to the CPU backend rather than drawing it with marks missing.
#![expect(
    clippy::panic,
    reason = "test code: an explanatory panic is the intended failure mode when no GPU adapter \
              is present, since skipping would report success while verifying nothing"
)]

#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;

use std::sync::Arc;

use pdf_render::{
    BackendError, BlendMode, Color, Command, DisplayList, FillRule, Image, ImageSource,
    MAX_GROUP_BLIT_PIXELS, Paint, Path, PathCommand, Point, Rasterizer as _, SampleAlpha, Size,
    SoftMask, SoftMaskKind, TargetSpec, Transform,
};
use render_gpu::{GpuRasterError, GpuRasterizer};

const GENEROUS: u64 = 1 << 30;

fn gpu() -> GpuRasterizer {
    match GpuRasterizer::new_headless() {
        Ok(rasterizer) => rasterizer,
        Err(e) => panic!("no GPU adapter available: {e}; these tests do not skip"),
    }
}

/// One isolated, unclipped group: a blit of the whole target (`render-raster`'s `group_cost.rs`).
fn a_group_spanning_the_page() -> Command {
    Command::Group {
        commands: Vec::new(),
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
        isolated: true,
        knockout: false,
        alpha_is_shape: false,
        blending: None,
    }
}

fn image_command(image: Image, transform: Transform) -> Command {
    Command::Image {
        image: ImageSource::Decoded(image),
        transform,
        alpha: 1.0,
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

/// An opaque black fill over a `width` × `height` page.
fn a_page_filled(width: f32, height: f32) -> Command {
    let mut path = Path::new();
    for command in [
        PathCommand::MoveTo(Point::new(0.0, 0.0)),
        PathCommand::LineTo(Point::new(width, 0.0)),
        PathCommand::LineTo(Point::new(width, height)),
        PathCommand::LineTo(Point::new(0.0, height)),
        PathCommand::Close,
    ] {
        path.push(command);
    }
    Command::Fill {
        path: Arc::new(path),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Solid(Color::BLACK),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    }
}

#[test]
fn a_page_past_the_group_bound_is_refused_before_its_masks_are_drawn() {
    let mut list = DisplayList::new(Size::new(595.0, 842.0));
    let target = TargetSpec::for_page(&list, 1.0, GENEROUS).expect("A4 at 1:1 fits the budget");
    // A mask the scene builder refuses on sight: four samples' grid over one sample's bytes.
    let unbuildable = Image {
        width: 2,
        height: 2,
        data: Arc::from(vec![0_u8; 4]),
        interpolate: false,
        sample_alpha: SampleAlpha::Shape,
        layout: pdf_render::SampleLayout::Rgba,
    };
    list.add_soft_mask(SoftMask {
        commands: vec![image_command(unbuildable, Transform::IDENTITY)],
        kind: SoftMaskKind::Alpha,
        transfer: None,
        luminance: None,
        black: None,
    })
    .expect("one mask is far inside the list's limits");
    let area = u64::from(target.width).saturating_mul(u64::from(target.height));
    let count = MAX_GROUP_BLIT_PIXELS
        .checked_div(area)
        .and_then(|whole| whole.checked_add(1))
        .expect("an A4 page at 1:1 has an area");
    for _ in 0..count {
        list.push(a_group_spanning_the_page());
    }
    let _gpu = gpu_lock::Hold::unless_software("vello-device");
    let mut backend = gpu();
    let refused = backend.rasterize(&list, target);
    assert!(
        matches!(
            refused,
            Err(GpuRasterError::Target(BackendError::GroupsTooCostly { .. }))
        ),
        "the bound was not asked first: {:?}",
        refused.err().map(|e| e.to_string())
    );
}

#[test]
fn an_image_wider_than_the_atlas_is_refused_by_name() {
    const WIDE: u32 = 9000;
    let mut list = DisplayList::new(Size::new(9000.0, 16.0));
    let target = TargetSpec::for_page(&list, 1.0, GENEROUS).expect("9000 x 16 fits the budget");
    assert_eq!((target.width, target.height), (WIDE, 16));
    // Opaque black, so that a page drawn without it is the medium's white where it should be.
    let samples: Vec<u8> = std::iter::repeat_n([0_u8, 0, 0, 255], (WIDE as usize) * 16)
        .flatten()
        .collect();
    let opaque = Image {
        width: WIDE,
        height: 16,
        data: Arc::from(samples),
        interpolate: false,
        sample_alpha: SampleAlpha::Shape,
        layout: pdf_render::SampleLayout::Rgba,
    };
    // §8.9.4: the unit square onto the whole page, one sample per pixel.
    list.push(image_command(
        opaque,
        Transform::new(9000.0, 0.0, 0.0, -16.0, 0.0, 16.0),
    ));
    let _gpu = gpu_lock::Hold::unless_software("vello-device");
    let mut backend = gpu();
    match backend.rasterize(&list, target) {
        Err(refused) if refused.to_string().contains("image atlas") => {}
        Err(other) => panic!("refused, but not by the atlas: {other}"),
        Ok(raster) => {
            let missing = raster
                .data
                .as_chunks::<4>()
                .0
                .iter()
                .filter(|px| px[0] > 128)
                .count();
            panic!(
                "drawn, with {missing} of {} pixels not the image's black",
                WIDE * 16
            );
        }
    }
}

#[test]
fn five_target_sized_masks_past_the_atlas_are_refused_by_name() {
    let mut list = DisplayList::new(Size::new(4000.0, 5600.0));
    let target = TargetSpec::for_page(&list, 1.0, GENEROUS).expect("4000 x 5600 fits the budget");
    let mut masks = Vec::new();
    for _ in 0..5 {
        masks.push(
            list.add_soft_mask(SoftMask {
                commands: Vec::new(),
                kind: SoftMaskKind::Alpha,
                transfer: None,
                luminance: None,
                black: None,
            })
            .expect("five masks are inside the list's limits"),
        );
    }
    for mask in masks {
        list.push(Command::Group {
            commands: vec![a_page_filled(4000.0, 5600.0)],
            alpha: 1.0,
            clip: None,
            mask: Some(mask),
            blend: BlendMode::Normal,
            isolated: true,
            knockout: false,
            alpha_is_shape: false,
            blending: None,
        });
    }
    let _gpu = gpu_lock::Hold::unless_software("vello-device");
    let mut backend = gpu();
    match backend.rasterize(&list, target) {
        Err(refused) if refused.to_string().contains("image atlas") => {}
        Err(other) => panic!("refused, but not by the atlas: {other}"),
        Ok(_) => panic!("five 4000 x 5600 masks were drawn through an 8192 x 8192 atlas"),
    }
}
