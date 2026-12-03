//! Device memory is released inside its device's lifetime section (ADR 4313; audit findings
//! 2475-R01 and 2475-R08).
//!
//! The section is the span a hook holds the shared adapter's lock for (ADR 2675): on the RX 580,
//! an allocation or a free by another process while a job is in flight corrupts the job and can
//! reset the card, so a free after the section ended is a free outside the lock. Each test reads
//! the device allocator's live allocations when the section ends and again after everything is
//! gone; the two must agree. The record is the process's, which nextest gives each test.
#![expect(
    clippy::expect_used,
    clippy::panic,
    reason = "test code: an explanatory panic is the intended failure mode"
)]

#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;

use std::sync::{Arc, Mutex};

use pdf_render::video::{Conversion, Planes, Signal};
use pdf_render::{
    BlendMode, Color, Command, DisplayList, FillRule, Paint, Path, PathCommand, Point, Size,
    TargetSpec, Transform,
};
use raster_gpu::wgpu;
use render_raster::{
    PresentFrame, QuorraRasterError, QuorraRasterizer, QuorraWindowRenderer, WindowTextures,
};

/// One device at a time in this process, so that the section that ends is the watched one's.
static ONE_DEVICE: Mutex<()> = Mutex::new(());

const WINDOW: (u32, u32) = (64, 48);

fn page() -> Arc<DisplayList> {
    let mut path = Path::new();
    path.push(PathCommand::MoveTo(Point::new(8.0, 8.0)));
    path.push(PathCommand::LineTo(Point::new(40.0, 8.0)));
    path.push(PathCommand::LineTo(Point::new(40.0, 30.0)));
    path.push(PathCommand::Close);
    let mut list = DisplayList::new(Size {
        width: 64.0,
        height: 48.0,
    });
    list.push(Command::Fill {
        path: Arc::new(path),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Solid(Color::rgb(0.1, 0.5, 0.2)),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    Arc::new(list)
}

fn target() -> TargetSpec {
    TargetSpec {
        width: WINDOW.0,
        height: WINDOW.1,
        transform: Transform::IDENTITY,
    }
}

/// A small 4:2:0 picture of mid grey.
fn convert_one(convert: impl FnOnce(&Planes<'_>, &Conversion)) {
    let (y, cb, cr) = (
        vec![128_u8; 16 * 8],
        vec![128_u8; 8 * 4],
        vec![128_u8; 8 * 4],
    );
    let planes = Planes {
        width: 16,
        height: 8,
        y: &y,
        cb: &cb,
        cr: &cr,
    };
    let conversion = Conversion::for_signal(Signal::default(), 8).expect("the default signal");
    convert(&planes, &conversion);
}

fn rasterizer() -> QuorraRasterizer {
    gpu_lock_hook::install();
    QuorraRasterizer::new_headless()
        .unwrap_or_else(|error| panic!("no adapter for raster: {error} — these tests do not skip"))
}

fn window_renderer() -> QuorraWindowRenderer {
    gpu_lock_hook::install();
    QuorraWindowRenderer::new_headless()
        .unwrap_or_else(|error| panic!("no adapter for raster: {error} — these tests do not skip"))
}

/// What the watched device held when its section ended, against what it holds now that every
/// owner has gone.
fn assert_nothing_released_after_the_section(device: &wgpu::Device, what: &str) {
    let at_end = gpu_lock_hook::at_lifetime_end()
        .unwrap_or_else(|| panic!("{what}: the device's lifetime section never ended"));
    let now = gpu_lock_hook::held(device);
    assert_eq!(
        at_end, now,
        "{what}: device memory was freed or allocated after the device's lifetime section ended"
    );
}

/// **A rasterizer's retained scene, its video pass and a sink that outlives it** are released
/// inside the section: the section lasts until the sink goes, and nothing is freed after it.
#[test]
fn a_rasterizers_memory_is_released_inside_its_section() {
    let _one = ONE_DEVICE.lock().expect("one device at a time");
    let mut rasterizer = rasterizer();
    let pages = [(&page(), target())];
    rasterizer
        .rasterize_frame(&PresentFrame {
            width: WINDOW.0,
            height: WINDOW.1,
            pages: &pages,
            raster: None,
            overlays: &[],
        })
        .expect("the device draws a triangle");
    convert_one(|planes, conversion| {
        rasterizer
            .convert_picture(planes, conversion)
            .expect("the device converts a picture");
    });
    let mut sink = rasterizer.video_sink();
    convert_one(|planes, conversion| {
        sink.convert(planes, conversion)
            .expect("the sink converts a picture");
    });
    let device = sink.device().clone();
    gpu_lock_hook::watch(device.clone());
    drop(rasterizer);
    assert!(
        gpu_lock_hook::at_lifetime_end().is_none(),
        "the section ended while the sink still held a texture on the device"
    );
    drop(sink);
    assert_nothing_released_after_the_section(&device, "a rasterizer and its sink");
}

/// **A window renderer's three lanes**, each holding a retained scene, are released inside the
/// section, and a host's texture kept by [`QuorraWindowRenderer::in_section`] keeps it open.
#[test]
fn a_window_renderers_memory_is_released_inside_its_section() {
    let _one = ONE_DEVICE.lock().expect("one device at a time");
    let mut renderer = window_renderer();
    let page_texture = renderer.in_section(
        renderer
            .layer_texture("the page", WINDOW.0, WINDOW.1)
            .expect("a small layer"),
    );
    let chrome_texture = renderer
        .layer_texture("the chrome", WINDOW.0, WINDOW.1)
        .expect("a small layer");
    let pages = [(&page(), target())];
    renderer
        .render(
            PresentFrame {
                width: WINDOW.0,
                height: WINDOW.1,
                pages: &pages,
                raster: None,
                overlays: &[],
            },
            WindowTextures {
                page: &page_texture,
                chrome: &chrome_texture,
            },
        )
        .expect("the device draws a triangle");
    drop(chrome_texture);
    let device = renderer.video_sink().device().clone();
    gpu_lock_hook::watch(device.clone());
    drop(renderer);
    assert!(
        gpu_lock_hook::at_lifetime_end().is_none(),
        "the section ended while a texture kept in it was alive"
    );
    drop(page_texture);
    assert_nothing_released_after_the_section(&device, "a window renderer");
}

/// **The instrument's control** (trap 13): a texture made on the device and released after the
/// device, outside any section, is seen.
#[test]
fn a_texture_released_after_the_section_is_seen() {
    let _one = ONE_DEVICE.lock().expect("one device at a time");
    let rasterizer = rasterizer();
    let device = rasterizer.video_sink().device().clone();
    let planted = device.create_texture(&wgpu::TextureDescriptor {
        label: Some("planted outside the section"),
        size: wgpu::Extent3d {
            width: 256,
            height: 256,
            depth_or_array_layers: 1,
        },
        mip_level_count: 1,
        sample_count: 1,
        dimension: wgpu::TextureDimension::D2,
        format: wgpu::TextureFormat::Rgba8Unorm,
        usage: wgpu::TextureUsages::TEXTURE_BINDING,
        view_formats: &[],
    });
    gpu_lock_hook::watch(device.clone());
    drop(rasterizer);
    let at_end = gpu_lock_hook::at_lifetime_end().expect("the section ended with the device");
    drop(planted);
    assert_ne!(
        at_end,
        gpu_lock_hook::held(&device),
        "a texture freed after the section must be seen, or the instrument sees nothing"
    );
}

/// **A layer past the adapter's side is refused by name before the device is asked** (2475-R08):
/// nothing reaches the uncaptured handler.
#[test]
fn a_layer_past_the_adapters_side_is_refused_by_name() {
    let _one = ONE_DEVICE.lock().expect("one device at a time");
    let renderer = window_renderer();
    let side = renderer.layer_texture("a probe", 1, 1).map(drop);
    assert!(side.is_ok(), "a one-pixel layer is made");
    let limit = renderer_limit(&renderer);
    let refused = renderer.layer_texture("too wide", limit + 1, 1);
    assert!(
        matches!(refused, Err(QuorraRasterError::LayerTooLarge { width, .. }) if width == limit + 1),
        "a layer one pixel past the side is refused by name: {refused:?}"
    );
    let heard = renderer.uncaptured().take();
    assert!(
        heard.is_none(),
        "the refusal reached the device's uncaptured handler: {heard:?}"
    );
}

/// The adapter's largest texture side, as the device reports it to raster.
fn renderer_limit(renderer: &QuorraWindowRenderer) -> u32 {
    renderer
        .video_sink()
        .device()
        .limits()
        .max_texture_dimension_2d
}
