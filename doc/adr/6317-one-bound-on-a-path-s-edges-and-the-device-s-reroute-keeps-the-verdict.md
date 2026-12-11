# 6317 — One bound on a path's edges for both processor rasterisers, and the device's reroute keeps the processor's verdict

Session 2764. Status: **accepted**. Context: ISO 32000-2 §C.1 (informative), §10.7.2; `CLAUDE.md`
principles 2 and 3, traps 5, 8 and 87; ADR 6285 (the bound in `render-cpu`'s aliased converter); raster's
ADRs 0080, 0081 and 0090 (`raster/doc/adr/`: the compute lane, its resident outlines, the hybrid).
Code: `crates/pdf-render/src/backend.rs` (`MOST_PATH_EDGES`), `crates/render-cpu/src/scan/aliased.rs`
(`MOST_EDGES` reads it), `crates/render-raster/src/lib.rs` (`options()` hands it to raster),
`raster/crates/raster-gpu/src/raster/flatten.rs` (`flatten_within`, `flatten_stroke_within`, `PathEdges`,
`edges_within`, `most_edges_of`), `encode/fill.rs` (`processor_would_flatten`), `encode/{clips,stroke,line,
expansion,parallel}.rs`, `resources.rs` (`winds_two_values`), `startup.rs` (`Options::max_path_edges`),
`error/render.rs` (`RenderError::PathEdges`), `crates/viewer-device/src/renderer/lanes.rs` (`remembered`).
Tests: `raster/crates/raster-gpu/tests/ceilings.rs`'s `a_fill_flattened_past_the_bound_on_a_path_s_edges_is_refused`,
`a_stroke_…`, `a_path_flattened_inside_the_bound_on_its_edges_is_drawn`,
`a_fill_the_processor_would_refuse_is_refused_where_the_device_takes_the_reroute` (failed first: the frame
drew) and its control `a_fill_inside_the_bound_on_its_edges_is_drawn_where_the_device_takes_the_reroute`;
`src/raster/tests/flatten.rs`'s `a_path_is_refused_past_the_bound_on_its_edges_and_flattened_at_it` and
`the_edge_count_without_the_points_is_the_flattening_s_own`.

## The finding

Raster's processor flattening halves one cubic at most sixteen times, and nothing bounded the sum over a
path. The corpus pages ADR 6285 was written for never reach it: `raster_scene::MAX_COORDINATE` refuses
their transforms at the scene boundary in 0.01 s. One step inside that boundary the shape is real, on a
hand-built page (trap 8: it shows the shape exists, not that documents state it): `huge-64.pdf`, one path
of 64 cubics 9e8 units across, filled — about 6.6 M edges at a quarter pixel (two such curves are
207 605). Before: the oracle drew it in 0.09 s, raster's `Coverage::Gpu` lane in 0.07 s, and its
`Coverage::Cpu` lane in 18.38 s at 440 MiB.

Bounding the processor's flattening did not refuse it on the graphics device: `lane_diff`'s `Coverage::Cpu`
lane still drew it, in 14.74 s. The test through `Device` was refused because it runs on llvmpipe, where
`Options::compute_assist` defaults off; on the RX 580 it defaults on, and the hybrid (raster ADR 0090) took
the fill off the processor — its tile is past the atlas, and the winding question answers yes for an
outline too crowded to ask — so the device flattened it under its own price. A perf profile of that run
holds 470 samples of processor time in all, 3 % of them in `flatten_cubic`: the 14.74 s were the device's.
So one frame on `Coverage::Cpu` was refused on one adapter and drawn on the next, against the hybrid's
own contract ("invisible except in time") and trap 87.

## The decision

1. **One number.** `pdf_render::MOST_PATH_EDGES`, 2^22: `render-cpu`'s `MOST_EDGES` reads it, and
   `render_raster::options()` hands it to every device as `Options::max_path_edges` (raster's
   `DEFAULT_MAX_PATH_EDGES` is the same figure, raster depending on nothing of this tree). Each rasteriser
   counts its own flattening against it, so one path states a different count to each: `render-cpu`
   draws `huge-64.pdf`, whose path past the measured range goes to the aliased converter at most 4 096
   chords a curve (at most 262 144 edges here), and raster halves until flat and refuses it. A frame raster refuses is drawn by the CPU backend
   (`remembered` keeps `PathEdges` as `Kept::Frame`), so the difference costs a frame on the processor and
   never a mark.
2. **Raster's processor flattening counts as it cuts** and stops with `PathEdges { limit }` past the bound —
   fills, clips and a stroke's centre line; grid fitting declines to fit past it, and the winding question
   answers as for a crowded outline. It checks per segment, so a refusal has made the bound and one curve.
3. **The reroute keeps the processor's verdict.** Before the hybrid takes a fill off the processor it asks
   whether the processor's own flattening stays inside the bound: not at all for a path whose depth-cap
   bound (2^17 points a cubic, one a line and a close) is inside it, otherwise by counting the flattening
   one curve at a time without keeping the path (`edges_within`). Past it, the fill stays on the processor
   and is refused there by name on every adapter.

## The two prices differ, and only one difference is right

The device's compute route prices a frame's edges at 16 bytes against `max_frame_bytes` (2 GiB by
default), about 2^27 edges a frame (`FrameBudgetExceeded`); its quadratic lane converts a cubic into at most
2^8 quadratics, charged to the resource budget. The path bound is 2^22 edges a path: 32 times smaller, and
it prices something else — the processor keeps one path's whole flattening at once and walks it row by
row, so the number bounds one allocation and one walk, where the device's bounds one frame's buffer.
**As memory prices the difference is right**: the buffer is the device's and the frame is what it holds,
and borrowing a processor's per-path figure would refuse frames the device holds with room to spare.
**As a time price neither is one, and that is not right**: inside the device's price `huge-16.pdf`'s 1.66 M
edges cost 4.27 s on the RX 580's reroute and `huge-64.pdf`'s 14.74 s, where `Coverage::Gpu` drew each in
under 0.2 s. This decision closes it under `Coverage::Cpu` past the path bound only; inside the bound, and
on `Coverage::Compute`, the lane a window takes on a moved view of a hardware adapter, the device's time
is unpriced.

## What it costs

`lane_diff`, release, `Coverage::Cpu` on the RX 580, one rayon thread:

| page | before | first fix | after |
|---|---|---|---|
| `huge-64.pdf` | drawn, 18.38 s, 440 MiB | drawn by the device, 14.74 s, 110 MiB | refused (`PathEdges`), 0.37 s; run 1.16 s, 109 MiB |
| `huge-16.pdf` | drawn, 4.71 s, 166 MiB | drawn, 4.06 s, 163 MiB | drawn, 4.27 s, 163 MiB |
| `PDFBOX-4778-0.pdf` | scene boundary, 0.02 s | the same | the same (oracle: refused by edges, 5.67 s) |

The count costs nothing for a path the depth cap alone keeps inside the bound (31 cubics and their
lines at most), and otherwise the halving of the path's
curves without the path's allocation, for fills the reroute would take; at the bound that is about a
tenth of a second. It was not measured on gated pages; the turn and launch gates at the merge see it where
a gated page's large fill reaches it. Round joins on straight segments are not counted: they grow with the
segments a path states, not past them.

## What this leaves

A time price on the device's compute route — `huge-16.pdf` inside both prices at 4.27 s — measured
against a zoom frame's latency before any figure is chosen, and `Coverage::Compute`'s admission with it.
