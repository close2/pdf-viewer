# 6285 — A path's edges are bounded in the aliased converter, and a path past the bound is refused by name

Session 2760. Status: **accepted**. Context: ISO 32000-2 §10.7.4, §C.1 (informative); `CLAUDE.md`
principles 1 and 3, trap 5; ADRs 5405 (the composited bound), 5767 and 5797 (the aliased converter).
Code: `crates/render-cpu/src/scan/aliased.rs` (`MOST_EDGES`, `stated_edges`, `walk`, `runs`),
`crates/render-cpu/src/lib.rs` (`CpuRasterError::PathEdges`), the `Result` carried from `scan::fill_as`
and `scan::mask_fill` to the command. Tests: `crates/render-cpu/tests/all/aliased_past_the_range.rs`'s
`a_fill_flattened_past_the_bound_on_a_path_s_edges_is_refused` and `a_clip_…`, which failed first (both
drew 4.2 M edges and returned a raster), and `a_path_flattened_inside_the_bound_on_its_edges_is_drawn`.

## The finding

Round 2755's census of both corpus caches found three first pages that never finished in
`scan::aliased`: `PDFBOX-4778-0.pdf` and `GHOSTSCRIPT-695040-0.zip-51.pdf` aborted on an allocation of
3 199 706 080 bytes of `Edge`s, and `GHOSTSCRIPT-695040-0.zip-37.pdf` ran past the wall clock in
`flatten`. Each is one stroke drawn past the measured range, whose outline's joins and caps are curves
millions of pixels across. `MOST_CHORDS` bounds one curve at 4 096 chords; nothing bounded their sum over
a path, and every strip and window converts the path again.

## The decision

A path's edges on the page's grid are counted from its segments before one is built — one for each
straight segment and each subpath's closing segment, `chords` for each curve, a horizontal one included —
and a path stating more than `MOST_EDGES`, 2^22 (160 MiB of 40-byte `Edge`s), is refused with
`CpuRasterError::PathEdges { edges, limit }`. The count also sizes the edges' vector exactly.

The refusal is the draw's, as `CompositedArea`'s is (ADR 5405): drawing the page without the mark would
be a plausible wrong image (trap 5), and nothing in this backend draws the mark within the bound. The
range's own argument in `scan`'s module — a path outside it is converted rather than refused, because a
refusal costs the page — still holds for the range; this is the one refusal the converter makes.
`safedocs survey` says it beside the composited refusals.

§C.1 describes the situation ("a particular PDF processor … will always have practical limits"), so the
number is this project's: a power of two, so that no measurement was fitted to. The witnesses state
60 933 384 edges (14.5 times the bound; both aborting pages) and 6 530 705 (1.56 times; the hanging one).
No census of the paths that pages with no fault ask was taken; the corpus gates at the merge are where a
gated page reaching the bound would show.

## What it costs

Measured on the witnesses (release `safedocs survey`, one rayon thread, 1.9 GiB data limit, 150 s wall):

| first page | before | after |
|---|---|---|
| `PDFBOX-4778-0.pdf` | abort, 8.7 s, 1 786 MiB | refused (60 933 384 edges), 4.2 s, 289 MiB |
| `GHOSTSCRIPT-695040-0.zip-51.pdf` | abort, 18.4 s, 1 787 MiB | refused (60 933 384), 5.5 s, 290 MiB |
| `GHOSTSCRIPT-695040-0.zip-37.pdf` | killed at 150 s, 766 MiB | refused (6 530 705), 2.3 s, 124 MiB |

The count is a second walk over each aliased path's segments (`mapped` and, per curve, `chords`), against
the regrowth of a vector sized from the path's points; the aliased converter is on no launch or turn path
(ADR 5797). Its cost on a page drawn aliased by request was not measured this round.

## The graphics device's lane

Read, not run: `raster/crates/raster-gpu/src/raster/flatten.rs`'s `flatten_cubic` caps one cubic at a
depth of 16 (2^16 pieces) and nothing bounds the sum over a path — the same shape — where the path is
flattened on the processor (`Coverage::Cpu`, and `Resources::winds_two_values` in the outline's own
space). The device's own route counts its edges and prices them against `max_frame_bytes` before the
buffer is made (`FrameBudgetExceeded`). `render-raster/examples/lane_diff` could not show the lanes on the
witness: it unwraps the oracle, which aborted before this change and refuses after it. Bounding raster's
processor lanes the same way is left, in order, to the next round.
