# 6518 — The compute count shows on a zoom step, and wants a sound bound first

Session 2789. Status: **accepted**; the cheaper first answer is built in ADR 6717 (the text page's count 3.2 → 1.85 ms).
Measures what ADR 6469 left unmeasured: the host cost of `edges_within` under `Coverage::Compute` on the
turn and launch gates' pages. `CLAUDE.md` principle 2; ADRs 6317, 6469; habits 52 and 87; trap 13.

## How it was measured

`crates/render-raster/examples/compute_count.rs` draws each page with two device configurations: the
shipped one, and the same options with `max_tile_time` raised to 10⁹ s. Under that bound the depth cap's
answer keeps every fill inside, and nothing is counted. Nothing else reads the option under this lane,
and every frame's bytes were equal across the arms on all seventeen pages, so the arms differ by the count
alone. The arms alternate device by device, four devices each. A device draws the page at 1× untimed,
then the turn gate's 2× step and six more steps of 1 % each, so that no frame repeats a view the lane
kept. The figure is the step row's (scene, encode, transfer, execute and other host time, without the
readback), the least of 28 frames an arm. The population is read from `doc/checks/turn-path.toml` and
`launch-path.toml` (page 1 of each launch document); `generated/shared-resources.pdf` is built by the
turn gate's harness and was not on disk. The RX 580 through RADV, one run, load average 64 rising to 123:

```sh
cargo build --release -p render-raster --example compute_count
WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json \
  target/release/examples/compute_count <file.pdf> <page> …   # the pairs the two check files name
```

| page | commands | encode, counted | encode, not counted | difference | frame, counted / not |
|---|---|---|---|---|---|
| ISO 32000-2 p101 | 3 007 | 6.49 ms | 1.26 ms | **+5.23** | 11.05 / 5.56 |
| `issue19802.pdf` | 1 032 | 2.54 | 0.52 | +2.03 | 6.31 / 3.92 |
| `bug1815476.pdf` | 1 489 | 1.95 | 0.86 | +1.09 | 5.33 / 4.09 |
| `issue13931.pdf` | 512 | 1.04 | 0.32 | +0.72 | 2.94 / 2.46 |
| `xfa_filled_imm1344e.pdf` | 574 | 0.94 | 0.27 | +0.67 | 3.50 / 2.74 |
| `PDF20_AN001-BPC.pdf` | 159 | 5.68 | 5.20 | +0.48 | 8.23 / 7.88 |
| ISO 32000-2 p1 | 547 | 0.70 | 0.31 | +0.40 | 3.98 / 3.23 |
| `opt_demo.pdf` | 463 | 2.15 | 1.79 | +0.35 | 5.42 / 4.82 |
| `issue14415.pdf` | 958 | 26.15 | 23.42 | +2.73 | 30.44 / 27.37 |
| `22060_A1_01_Plans.pdf` | 54 | 16.34 | 12.81 | +3.53 | 19.84 / 15.64 |
| `bug1743245.pdf` | 269 | 149.43 | 116.46 | **+32.96** | 158.69 / 118.72 |

Six more pages are photographs, shadings or meshes whose encode is under 13 ms and moved by less than its
noise (−0.4 to 0 ms): `personwithdog`, `issue12841_reduced`, `images`, `bug1721218_reduced`, WTPDF p1,
and the Type 3 tiling `ContentStreamNoCycleType3insideType3.pdf`, which is unresolved by this run. Its
frames take 1 to 3 s at this load, and its least and its median fall on opposite sides (encode 954
against 1 286 ms least, 2 868 against 2 036 median).

## The decision

1. **The count shows, and it is the frame's largest host cost on text.** On the text page a zoom step's
   encode is five times what it is without the count, and the frame doubles. That is 1.7 µs a command,
   most of them glyphs past the cap's bound. A gesture pays it on every frame, because a replay
   re-prices each fill at its new view.
2. **The cheaper first answer is a bound on each curve's halving depth, guarded by magnitude.** In exact
   arithmetic a piece is flat for `flatten_cubic` once both second differences of its control points,
   `D1 = p0 − 2p1 + p2` and `D2 = p1 − 2p2 + p3`, are within its tolerance. A control's distance from the
   chord is at most `|2D1 + D2| / 3` and `|D1 + 2D2| / 3`, and the degenerate chord's test reads the same
   two. A halving at `t = ½` gives each half `D1/4` and `(D1 + D2)/8` or their mirror, so `M = max(|D1|,
   |D2|)` falls by four a level. So `⌈log₄(M / tolerance)⌉` levels suffice, and that many pieces bound the
   curve, under the cap. This is **not sound in `f32` as it stands**, for ADR 6469's reason: where the
   spacing of `f32` at the curve's coordinates passes its tolerance, the midpoints stall and the curve
   halves to the cap. The bound may answer only where every transformed control is small enough that its
   rounding stays far below the tolerance, with a level of slack, and the count stays the answer everywhere
   else. The arches 9e8 units across and a planted tiny curve at large coordinates must still reach it.
3. **Built in the next round, failing first**: a property test of the bound against `flatten_cubic`'s own
   piece count over scales and offsets, the planted case, and this example re-run with the bound beside
   the count. Not here, because the round's calls ran out with its other item.

## What it costs, and what is left

Until it is built, the count is paid as measured above. `tests/turn_path.rs`'s step rows on ISO p101 and
`issue19802` are where the merge's turn gate meets it.
