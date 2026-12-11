//! What the compute lane's time follows: edges, rows, cells or tiles (ADR 6469).
//!
//! The lane's caller designed a time price for this lane — so much an edge and so much an
//! accumulator cell, summed over a frame's fills — and owed a measurement before any figure:
//! 4.27 s over a page of 1.66 M edges is 2.6 µs an edge, far above what a device spends on one
//! edge, so which figure the time follows has to be found rather than assumed. The shaders in
//! `src/compute.rs` say where to look. The count and the emit walk a tile's outline in **one
//! invocation per tile**; the deposit runs **one invocation per tile row, and each loops over
//! every edge of its tile**. So each series below moves one figure and holds the others:
//!
//! - `edges` — one tile, a regular polygon of `n` edges: the walk's length;
//! - `star` — one tile, a star of `n` edges, each crossing a fifth of the tile's rows: the slabs
//!   the deposit writes, beside the edges it only reads;
//! - `rows` — one tile of 65 536 edges, its height moved: the deposit's invocations;
//! - `cells` — one tile of three edges, its area moved: the accumulator;
//! - `tiles` — `n` tiles of 1 024 edges each: whether tiles are paid one after another or side
//!   by side;
//! - `cubics` — `n` cubics 9e8 units across, which the device flattens to its depth cap: edges
//!   made by the halving rather than stated.
//!
//! Each configuration draws once to compile and size the lane, then [`REPEATS`] timed frames, and
//! the medians are printed: the two compute passes' timestamps, the frame's `execute`, and the
//! wall around [`Device::render`]. The edges are the device's own count of the frame
//! (`Counters::compute_edges`), not the figure the scene was built to state.
//!
//! One tab-separated line a configuration, for the fit in ADR 6469:
//!
//! ```sh
//! cargo run --release -p raster-gpu --example compute_price -- RADV llvmpipe
//! ```
//!
//! `--processor` draws the same fills on raster's processor lane instead (`Coverage::Cpu`, the
//! reroute off), whose time is the frame's `encode`, each timed frame a quarter pixel from the
//! last so that the lane rasterises it rather than reading back what it kept; `--hybrid` draws
//! them on `Coverage::Cpu` with the reroute on, as a hardware adapter does by default. A frame the
//! device refuses is printed as refused, with the time the refusal took; `--series <name>` keeps one series. `--check`
//! draws the smallest configuration of each series on llvmpipe and asserts that the device counted
//! the edges each polygon states.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::print_stdout,
    clippy::cast_precision_loss,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::arithmetic_side_effects,
    reason = "a measurement example: the lines on stdout are the point, the casts and the \
              arithmetic are of extents inside a 2 048-texel target and counts below a few \
              million, and a device that will not draw is the end of the run"
)]

use std::time::{Duration, Instant};

use raster_gpu::{Coverage, Device, Frame, Options, Target, Viewport};
use raster_scene::{
    Affine, BlendMode, Color, Compose, FillRule, Paint, Point, Scene, SceneBuilder, Segment,
};

/// The target's side: large enough for the tallest tile of the `rows` series.
const SIDE: u32 = 2048;

/// Timed frames a configuration, after its untimed first.
const REPEATS: usize = 5;

/// A frame past this wall is timed twice rather than [`REPEATS`] times: the device is shared,
/// and holding it for half a minute to tighten a median of seconds buys nothing.
const LONG: Duration = Duration::from_secs(2);

const INK: Color = Color::new(0.1, 0.1, 0.1, 1.0);

/// One configuration: its series, the figure the series moves, the outlines and where each is
/// placed, and the rows the scene states (the sum of its tiles' heights).
struct Config {
    series: &'static str,
    parameter: u64,
    outline: Vec<Segment>,
    placements: Vec<Affine>,
    rows: u64,
}

/// A closed polygon through `points`.
fn polygon(points: impl Iterator<Item = Point>) -> Vec<Segment> {
    let mut path = Vec::new();
    for (i, point) in points.enumerate() {
        path.push(if i == 0 {
            Segment::MoveTo(point)
        } else {
            Segment::LineTo(point)
        });
    }
    path.push(Segment::Close);
    path
}

/// A regular polygon of `n` edges, radius `rx` across and `ry` down, centred on the origin.
fn ring(n: u64, rx: f32, ry: f32) -> Vec<Segment> {
    polygon((0..n).map(|i| {
        let angle = std::f64::consts::TAU * i as f64 / n as f64;
        Point::new(rx * angle.cos() as f32, ry * angle.sin() as f32)
    }))
}

/// A star of `n` edges (`n` even) between radii `inner` and `outer`, centred on the origin.
fn star(n: u64, inner: f32, outer: f32) -> Vec<Segment> {
    polygon((0..n).map(|i| {
        let angle = std::f64::consts::TAU * i as f64 / n as f64;
        let radius = if i % 2 == 0 { outer } else { inner };
        Point::new(radius * angle.cos() as f32, radius * angle.sin() as f32)
    }))
}

/// `n` arches side by side on the target's middle row, 9e8 units across in all and 4.5e8 units
/// high, each its own subpath closed along the row it stands on, with a gap between neighbours:
/// the size of the hand-built pages ADR 6317 measured, whose halving runs far deeper than any
/// glyph's. No arch meets another, so the outline winds two values and the lane takes it.
fn cubics(n: u64) -> Vec<Segment> {
    let middle = SIDE as f32 / 2.0;
    let (start, across, rise) = (-4.5e8_f32, 9e8_f32, 4.5e8_f32);
    let width = across / n as f32;
    let mut path = Vec::new();
    for i in 0..n {
        let x = start + width * i as f32;
        let (left, right) = (x + width / 64.0, x + width - width / 64.0);
        let third = (right - left) / 3.0;
        path.push(Segment::MoveTo(Point::new(left, middle)));
        path.push(Segment::CubicTo {
            c1: Point::new(left + third, middle - rise),
            c2: Point::new(left + 2.0 * third, middle - rise),
            to: Point::new(right, middle),
        });
        path.push(Segment::Close);
    }
    path
}

/// The middle of the target, where a single tile is placed.
fn centre() -> Affine {
    Affine::translate(SIDE as f32 / 2.0, SIDE as f32 / 2.0)
}

/// Every configuration, smallest of each series first; `check` keeps only those.
fn configs(check: bool) -> Vec<Config> {
    let take = |values: &[u64]| -> Vec<u64> {
        if check {
            values[..1].to_vec()
        } else {
            values.to_vec()
        }
    };
    let mut all = Vec::new();
    for n in take(&[1 << 10, 1 << 12, 1 << 14, 1 << 16, 1 << 18, 1 << 20]) {
        all.push(Config {
            series: "edges",
            parameter: n,
            outline: ring(n, 250.0, 250.0),
            placements: vec![centre()],
            rows: 501,
        });
    }
    for n in take(&[1 << 10, 1 << 12, 1 << 14, 1 << 16, 1 << 18]) {
        all.push(Config {
            series: "star",
            parameter: n,
            outline: star(n, 50.0, 250.0),
            placements: vec![centre()],
            rows: 501,
        });
    }
    for height in take(&[32, 128, 512, 2000]) {
        all.push(Config {
            series: "rows",
            parameter: height,
            outline: ring(1 << 16, 250.0, height as f32 / 2.0),
            placements: vec![centre()],
            rows: height + 1,
        });
    }
    for side in take(&[128, 512, 1024, 2000]) {
        let s = side as f32;
        all.push(Config {
            series: "cells",
            parameter: side,
            outline: polygon(
                [Point::new(0.0, 0.0), Point::new(s, 0.0), Point::new(0.0, s)].into_iter(),
            ),
            placements: vec![Affine::translate(16.0, 16.0)],
            rows: side,
        });
    }
    for count in take(&[1, 16, 256, 1024, 4096]) {
        let per_row = SIDE / 32;
        all.push(Config {
            series: "tiles",
            parameter: count,
            outline: ring(1 << 10, 12.0, 12.0),
            placements: (0..count as u32)
                .map(|i| {
                    Affine::translate(
                        16.0 + 32.0 * (i % per_row) as f32,
                        16.0 + 32.0 * (i / per_row) as f32,
                    )
                })
                .collect(),
            rows: count * 25,
        });
    }
    for n in take(&[1, 2, 4, 8, 16]) {
        all.push(Config {
            series: "cubics",
            parameter: n,
            outline: cubics(n),
            placements: vec![Affine::IDENTITY],
            rows: u64::from(SIDE),
        });
    }
    all
}

/// The scene of one configuration: its outline uploaded once and filled at each placement.
fn scene(device: &mut Device, config: &Config) -> Scene {
    let outline = device.upload_outline(&config.outline).unwrap();
    let mut builder = SceneBuilder::new();
    for placement in &config.placements {
        builder
            .fill(
                outline,
                *placement,
                FillRule::NonZero,
                Paint::Solid(INK),
                None,
                BlendMode::Normal,
                Compose::SrcOver,
                None,
            )
            .unwrap();
    }
    builder.finish()
}

/// A named phase's device time in `frame`, zero where the frame did not record it.
fn phase(frame: &Frame, name: &str) -> Duration {
    frame
        .timings()
        .phases
        .iter()
        .filter(|(phase, _)| *phase == name)
        .map(|(_, spent)| *spent)
        .sum()
}

fn median(mut values: Vec<f64>) -> f64 {
    values.sort_by(f64::total_cmp);
    values[values.len() / 2]
}

fn milliseconds(d: Duration) -> f64 {
    d.as_secs_f64() * 1e3
}

/// One configuration's timed frames, printed as one line.
fn measure(
    device: &mut Device,
    adapter: &str,
    target: &wgpu::Texture,
    config: &Config,
    moved: bool,
) -> u64 {
    let viewport = Viewport::full(SIDE, SIDE, Affine::IDENTITY);
    let scene = scene(device, config);
    let started = Instant::now();
    let first = match device.render(&scene, &viewport, Target::Texture(target)) {
        Ok(frame) => frame,
        Err(refusal) => {
            println!(
                "{adapter}\t{}\t{}\trefused in {:.3} ms: {refusal}",
                config.series,
                config.parameter,
                milliseconds(started.elapsed())
            );
            return 0;
        }
    };
    let repeats = if started.elapsed() > LONG { 2 } else { REPEATS };
    let mut times: [Vec<f64>; 5] = Default::default();
    let mut last = first;
    for repeat in 0..repeats {
        // The processor lane keeps a frame's coverage for the next frame at the same view, so
        // its frames are moved a quarter pixel apart: each is then rasterised, not replayed.
        let shift = if moved {
            0.25 * (repeat + 1) as f32
        } else {
            0.0
        };
        let viewport = Viewport::full(SIDE, SIDE, Affine::translate(shift, 0.0));
        let started = Instant::now();
        let frame = device
            .render(&scene, &viewport, Target::Texture(target))
            .expect("a timed frame draws");
        let wall = started.elapsed();
        times[0].push(milliseconds(phase(&frame, "compute count pass")));
        times[1].push(milliseconds(phase(&frame, "compute emit+deposit")));
        times[2].push(milliseconds(frame.timings().execute));
        times[3].push(milliseconds(wall));
        times[4].push(milliseconds(frame.timings().encode));
        last = frame;
    }
    let counters = last.counters();
    let [count, deposit, execute, wall, encode] = times.map(median);
    println!(
        "{adapter}\t{}\t{}\t{}\t{}\t{}\t{}\t{}\t{count:.3}\t{deposit:.3}\t{execute:.3}\t{wall:.3}\t{encode:.3}\t{:?}",
        config.series,
        config.parameter,
        config.placements.len(),
        counters.compute_edges,
        counters.tiles,
        counters.coverage.texels,
        config.rows,
        last.timings().execute_provenance,
    );
    counters.compute_edges
}

fn main() {
    let arguments: Vec<String> = std::env::args().skip(1).collect();
    let check = arguments.iter().any(|arg| arg == "--check");
    let processor = arguments.iter().any(|arg| arg == "--processor");
    let hybrid = arguments.iter().any(|arg| arg == "--hybrid");
    let series = arguments
        .iter()
        .position(|arg| arg == "--series")
        .and_then(|at| arguments.get(at + 1))
        .cloned();
    let named: Vec<String> = arguments
        .iter()
        .filter(|arg| !arg.starts_with("--") && Some(*arg) != series.as_ref())
        .cloned()
        .collect();
    let adapters: Vec<String> = if check {
        vec!["llvmpipe".into()]
    } else if named.is_empty() {
        vec!["RADV".into(), "llvmpipe".into()]
    } else {
        named
    };
    let configs: Vec<Config> = configs(check)
        .into_iter()
        .filter(|config| {
            series
                .as_deref()
                .is_none_or(|wanted| wanted == config.series)
        })
        .collect();
    println!(
        "adapter\tseries\tparameter\tfills\tedges\ttiles\ttexels\trows\tcount_ms\tdeposit_ms\texecute_ms\twall_ms\tencode_ms\tclock"
    );
    for adapter in &adapters {
        let Ok(mut device) = Device::headless(&Options {
            adapter: Some(adapter.clone()),
            coverage: if processor || hybrid {
                Coverage::Cpu
            } else {
                Coverage::Compute
            },
            compute_assist: Some(hybrid),
            ..Options::default()
        }) else {
            eprintln!("adapter '{adapter}' unavailable; skipped");
            continue;
        };
        eprintln!("== {} ==", device.description());
        let target = {
            let (gpu, _) = device.wgpu();
            gpu.create_texture(&wgpu::TextureDescriptor {
                label: Some("compute_price target"),
                size: wgpu::Extent3d {
                    width: SIDE,
                    height: SIDE,
                    depth_or_array_layers: 1,
                },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
                view_formats: &[],
            })
        };
        for config in &configs {
            let edges = measure(&mut device, adapter, &target, config, processor);
            // A polygon states its edges exactly, so the device's count must be that figure: a
            // series whose edges were not the ones it was built to move measures nothing.
            if !processor && !hybrid && matches!(config.series, "edges" | "star" | "rows" | "tiles")
            {
                let stated = (config.outline.len() as u64 - 1) * config.placements.len() as u64;
                assert_eq!(edges, stated, "{} {}", config.series, config.parameter);
            }
        }
    }
}
