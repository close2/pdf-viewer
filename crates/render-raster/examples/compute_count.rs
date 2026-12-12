//! What the compute lane's edge count costs the host on a zoom step: the same steps drawn with the
//! count and without it, device by device in one process (ADR 6518).
//!
//! Under `Coverage::Compute`, the lane a window takes on every moved view of a hardware adapter,
//! raster prices each fill's tile before it seats it (ADR 6469). The depth cap's bound on the fill's
//! edges answers first where it alone keeps the tile inside the bound on one tile's time; otherwise
//! the fill's flattening is *counted* on the host, curve by curve. Past four or five curves the cap's
//! bound no longer answers, so the count runs for nearly every glyph, and a replay runs it again at
//! every new view. This example asks what that costs a frame.
//!
//! **The arm without the count is the shipped tree with `Options::max_tile_time` raised to
//! [`UNCOUNTED`]**, under which the cap's bound keeps every fill inside and nothing is counted. Under
//! this lane nothing else reads that option, so the two arms differ by the count alone. Each frame's
//! bytes are hashed, and the two arms' hashes at one view must be equal: that says the count decided
//! nothing that draws on the page. The priced arm's hashes are folded into one digest and printed, so
//! that two builds — the library with a cheaper first answer and without it — can be shown to draw
//! the same bytes.
//!
//! **Each sample is a device of its own, and the arms alternate**, so that the machine's load falls
//! on both alike. A device draws the page at 1×, then the turn gate's step at 2×, then [`STEPS`] more
//! a little further each. A frame at a view the lane has already drawn is answered from what it kept,
//! so every timed frame is at a view of its own. A frame's figure is the turn gate's step row: scene,
//! encode, transfer, execute and the device's other host time, without the readback
//! (`tests/support/frame_cost.rs`). Each arm's minimum and median over its frames are printed, with
//! the difference of the minima, and the encode's beside them.
//!
//! ```sh
//! cargo build --release -p render-raster --example compute_count
//! WGPU_BACKEND=vulkan target/release/examples/compute_count <file.pdf> <page> [<file.pdf> <page> …]
//! COMPUTE_COUNT_SAMPLES=8 target/release/examples/compute_count …   # devices per arm, default 4
//! ```
#![allow(
    clippy::expect_used,
    clippy::panic,
    clippy::cast_precision_loss,
    missing_docs
)]

#[path = "../../../tools/conformance/test-support/gpu_lock.rs"]
mod gpu_lock;
#[path = "../../../tools/conformance/test-support/gpu_lock_hook.rs"]
mod gpu_lock_hook;

use std::sync::Arc;
use std::time::Duration;

use pdf_render::{DisplayList, TargetSpec, Transform};
use pdf_syntax::Document;
use render_raster::{FrameCost, PresentFrame, QuorraRasterizer};

/// The window every frame is drawn in, the turn gate's (`tests/support/frame_cost.rs`).
const WINDOW: (u32, u32) = (1600, 1000);

/// The bound on one tile's time under which nothing is counted. On either adapter class's price a
/// fill would need tens of millions of curves before the depth cap's bound left this bound's tile.
const UNCOUNTED: Duration = Duration::from_secs(1_000_000_000);

/// The frames each device draws after the gate's step, each at a magnification of its own.
const STEPS: usize = 6;

/// Whether the device prices each tile as shipped or is given a bound that nothing reaches.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Arm {
    Priced,
    Uncounted,
}

impl Arm {
    fn options(self) -> raster_gpu::Options {
        match self {
            Self::Priced => render_raster::options(),
            Self::Uncounted => raster_gpu::Options {
                max_tile_time: UNCOUNTED,
                ..render_raster::options()
            },
        }
    }

    fn index(self) -> usize {
        match self {
            Self::Priced => 0,
            Self::Uncounted => 1,
        }
    }
}

/// One frame's figures, in milliseconds.
#[derive(Debug, Clone, Copy)]
struct Figure {
    frame: f64,
    encode: f64,
}

impl Figure {
    fn of(cost: &FrameCost) -> Self {
        let frame = cost
            .scene
            .saturating_add(cost.device.saturating_sub(cost.readback));
        Self {
            frame: ms(frame),
            encode: ms(cost.encode),
        }
    }
}

fn ms(span: Duration) -> f64 {
    span.as_secs_f64() * 1e3
}

/// The one-minute load average, or `None` where this system publishes none.
fn load_average() -> Option<f64> {
    let text = std::fs::read_to_string("/proc/loadavg").ok()?;
    text.split_whitespace().next()?.parse().ok()
}

/// The page centred in [`WINDOW`] at `zoom`, as the turn gate places it.
fn placed(list: &DisplayList, zoom: f32) -> TargetSpec {
    let page = TargetSpec::for_page(list, zoom, 1 << 30).expect("a target");
    let size = list.page_size;
    let centre = Transform::translate(
        (WINDOW.0 as f32).mul_add(0.5, -(size.width * zoom * 0.5)),
        (WINDOW.1 as f32).mul_add(0.5, -(size.height * zoom * 0.5)),
    );
    TargetSpec {
        width: WINDOW.0,
        height: WINDOW.1,
        transform: page.transform.then(centre),
    }
}

/// Draws `list` at `zoom` and returns the FNV-1a hash of the frame's bytes.
fn draw(backend: &mut QuorraRasterizer, list: &Arc<DisplayList>, zoom: f32) -> Result<u64, String> {
    let target = placed(list, zoom);
    let frame = PresentFrame {
        width: target.width,
        height: target.height,
        pages: &[(list, target)],
        raster: None,
        overlays: &[],
    };
    let drawn = backend
        .rasterize_frame(&frame)
        .map_err(|error| error.to_string())?;
    Ok(drawn.data.iter().fold(0xcbf2_9ce4_8422_2325_u64, |h, &b| {
        (h ^ u64::from(b)).wrapping_mul(0x0100_0000_01b3)
    }))
}

/// One device's frames on `arm`: the page at 1×, untimed, then the step and the [`STEPS`] after it,
/// each with its figures and its hash.
fn sample(list: &Arc<DisplayList>, arm: Arm) -> Result<(Vec<Figure>, Vec<u64>), String> {
    let mut backend = QuorraRasterizer::with_options(&arm.options()).expect("an adapter");
    backend.set_coverage(raster_gpu::Coverage::Compute);
    draw(&mut backend, list, 1.0)?;
    let mut figures = Vec::with_capacity(STEPS + 1);
    let mut hashes = Vec::with_capacity(STEPS + 1);
    for step in 0..=STEPS {
        let zoom = 2.0 * (step as f32).mul_add(0.01, 1.0);
        hashes.push(draw(&mut backend, list, zoom)?);
        figures.push(Figure::of(&backend.last_frame()));
    }
    Ok((figures, hashes))
}

/// The least and the median of `values`.
fn least_and_median(mut values: Vec<f64>) -> (f64, f64) {
    values.sort_by(f64::total_cmp);
    let least = values.first().copied().unwrap_or(f64::NAN);
    let median = values.get(values.len() / 2).copied().unwrap_or(f64::NAN);
    (least, median)
}

fn main() {
    gpu_lock_hook::install();
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    assert!(
        !arguments.is_empty() && arguments.len().is_multiple_of(2),
        "pairs of <file.pdf> <page>"
    );
    let samples: usize = std::env::var("COMPUTE_COUNT_SAMPLES")
        .ok()
        .and_then(|n| n.parse().ok())
        .unwrap_or(4);
    let before = load_average();
    println!(
        "compute count: {samples} devices an arm, {} frames each, {}×{} window, load average {}",
        STEPS + 1,
        WINDOW.0,
        WINDOW.1,
        before.map_or_else(|| "?".to_owned(), |load| format!("{load:.1}"))
    );
    println!(
        "page\tcommands\tframe priced least\tmedian\tframe uncounted least\tmedian\tdifference\tshare\tencode priced least\tencode uncounted least\tdifference\tbytes\tdigest"
    );
    for pair in arguments.chunks(2) {
        let path = &pair[0];
        let index: usize = pair[1].parse().expect("a page number");
        let document = Document::open(std::fs::read(path).expect("the document is readable"))
            .expect("it opens");
        let page = pdf_model::Pages::new(&document)
            .get(index.saturating_sub(1))
            .expect("that page exists");
        let list = Arc::new(pdf_model::content::interpret(&document, &page).display_list);
        let mut figures: [Vec<Figure>; 2] = [Vec::new(), Vec::new()];
        let mut equal = true;
        let mut refused: Option<String> = None;
        let mut digest: Option<u64> = None;
        for at in 0..samples {
            // The arm that goes first alternates, so neither is always the one drawn after the other.
            let order = if at.is_multiple_of(2) {
                [Arm::Priced, Arm::Uncounted]
            } else {
                [Arm::Uncounted, Arm::Priced]
            };
            let mut hashes: [Vec<u64>; 2] = [Vec::new(), Vec::new()];
            for arm in order {
                match sample(&list, arm) {
                    Ok((drawn, digests)) => {
                        figures[arm.index()].extend(drawn);
                        hashes[arm.index()] = digests;
                    }
                    Err(error) => refused = Some(format!("{arm:?} refused: {error}")),
                }
            }
            equal &= hashes[0] == hashes[1];
            let folded = hashes[0]
                .iter()
                .fold(0xcbf2_9ce4_8422_2325_u64, |h, &frame| {
                    (h ^ frame).wrapping_mul(0x0100_0000_01b3)
                });
            equal &= digest.is_none_or(|first| first == folded);
            digest.get_or_insert(folded);
        }
        if let Some(refusal) = refused {
            println!("{path} p{index}\t{refusal}");
            continue;
        }
        let [priced, uncounted] = figures;
        let (frame_priced, frame_priced_median) =
            least_and_median(priced.iter().map(|f| f.frame).collect());
        let (frame_uncounted, frame_uncounted_median) =
            least_and_median(uncounted.iter().map(|f| f.frame).collect());
        let (encode_priced, _) = least_and_median(priced.iter().map(|f| f.encode).collect());
        let (encode_uncounted, _) = least_and_median(uncounted.iter().map(|f| f.encode).collect());
        let difference = frame_priced - frame_uncounted;
        println!(
            "{path} p{index}\t{}\t{frame_priced:.3}\t{frame_priced_median:.3}\t{frame_uncounted:.3}\t{frame_uncounted_median:.3}\t{difference:+.3}\t{:+.1}%\t{encode_priced:.3}\t{encode_uncounted:.3}\t{:+.3}\t{}\t{:016x}",
            list.command_count(),
            100.0 * difference / frame_uncounted,
            encode_priced - encode_uncounted,
            if equal { "equal" } else { "DIFFER" },
            digest.unwrap_or_default()
        );
    }
    println!(
        "load average {}",
        load_average().map_or_else(|| "?".to_owned(), |load| format!("{load:.1}"))
    );
}
