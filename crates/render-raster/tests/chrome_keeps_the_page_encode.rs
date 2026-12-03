//! The window's chrome changing does not cost the page its retained encode.
//!
//! `QuorraWindowRenderer` draws the page and the chrome as two lanes on one device, each with its
//! own caches, so that neither evicts the other's resources. They still shared one thing: the
//! device's resource generation, which every release moves and every retained encode was keyed
//! on. The chrome is rebuilt for a caret blink, a hover or a drag, and its rebuild releases the
//! previous chrome's resources — so the page, unchanged, was encoded again on the frame after
//! (review 2475, R02). raster now asks whether a release touched anything the held encode names
//! (ADR 4406), and the page replays while the chrome changes under it.
#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;

use std::sync::Arc;

use pdf_render::{
    BlendMode, Color, Command, DisplayList, FillRule, Paint, Path, PathCommand, Point, Size,
    TargetSpec, Transform,
};
use raster_gpu::EncodeSource;
use render_raster::{PresentFrame, QuorraWindowRenderer, WindowTextures};

/// The window every frame is drawn into.
const WINDOW: (u32, u32) = (200, 150);

const PAGE: Size = Size {
    width: 200.0,
    height: 150.0,
};

/// One filled rectangle on a list of its own, a new `Arc<Path>` each call — what a host's chrome
/// rebuilt for a frame is.
fn one_fill(x0: f32, y0: f32, x1: f32, y1: f32, colour: Color) -> DisplayList {
    let mut path = Path::new();
    for command in [
        PathCommand::MoveTo(Point::new(x0, y0)),
        PathCommand::LineTo(Point::new(x1, y0)),
        PathCommand::LineTo(Point::new(x1, y1)),
        PathCommand::LineTo(Point::new(x0, y1)),
        PathCommand::Close,
    ] {
        path.push(command);
    }
    let mut list = DisplayList::new(PAGE);
    list.push(Command::Fill {
        path: Arc::new(path),
        transform: Transform::IDENTITY,
        fill_rule: FillRule::NonZero,
        paint: Paint::Solid(colour),
        clip: None,
        mask: None,
        blend: BlendMode::Normal,
    });
    list
}

#[test]
fn a_changing_chrome_leaves_the_page_replaying() {
    gpu_lock_hook::install();
    let mut renderer = QuorraWindowRenderer::new_headless()
        .unwrap_or_else(|error| panic!("no adapter available for raster: {error}"));
    let page = Arc::new(one_fill(
        20.0,
        20.0,
        120.0,
        100.0,
        Color::rgb(0.9, 0.1, 0.1),
    ));
    let placed = TargetSpec {
        width: WINDOW.0,
        height: WINDOW.1,
        transform: Transform::IDENTITY,
    };
    let pages = [(&page, placed)];
    let texture_page = renderer
        .layer_texture("the page", WINDOW.0, WINDOW.1)
        .expect("a window-sized layer is inside every adapter's limits");
    let texture_chrome = renderer
        .layer_texture("the chrome", WINDOW.0, WINDOW.1)
        .expect("a window-sized layer is inside every adapter's limits");
    let mut sources = Vec::new();
    for frame in 0..10_u8 {
        // Two chromes in turn, each rebuilt from new allocations: a caret that blinks.
        let chrome = if frame % 2 == 0 {
            one_fill(0.0, 0.0, 200.0, 12.0, Color::rgb(0.2, 0.4, 0.9))
        } else {
            one_fill(0.0, 0.0, 200.0, 16.0, Color::rgb(0.2, 0.9, 0.4))
        };
        renderer
            .render(
                PresentFrame {
                    width: WINDOW.0,
                    height: WINDOW.1,
                    pages: &pages,
                    raster: None,
                    overlays: &[&chrome],
                },
                WindowTextures {
                    page: &texture_page,
                    chrome: &texture_chrome,
                },
            )
            .expect("the device draws a window of rectangles");
        sources.push(
            renderer
                .last_frame()
                .encode_source
                .expect("a drawn frame has an encode source"),
        );
    }
    eprintln!("the page's encode, frame by frame: {sources:?}");
    assert_eq!(sources[0], EncodeSource::Encoded, "the first frame encodes");
    let encoded_again: Vec<usize> = sources
        .iter()
        .enumerate()
        .skip(2)
        .filter(|(_, source)| **source != EncodeSource::Replayed)
        .map(|(frame, _)| frame)
        .collect();
    assert!(
        encoded_again.is_empty(),
        "the unchanged page was encoded again at frames {encoded_again:?} because the chrome \
         changed: {sources:?}"
    );
}
