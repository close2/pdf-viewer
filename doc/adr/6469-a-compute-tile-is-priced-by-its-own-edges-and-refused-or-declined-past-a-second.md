# 6469 — A compute tile is priced by its own edges, and refused or declined past a second

Session 2783. Status: **accepted**; the count's host cost is measured in ADR 6518 (5.2 ms of a text page's zoom step). Builds ADR 6422 on a measured price, and amends its design point 2:
the price is one tile's, not a sum over the frame's fills. `CLAUDE.md` principle 2 (past the warning
bound the lane with the smaller prediction draws, said out loud); ADRs 1831, 6317, 6422; raster's
ADRs 0081, 0090, 0095; trap 87.

## What was measured

`raster/crates/raster-gpu/examples/compute_price.rs` fills one tile, or many, under `Coverage::Compute`
and prints the medians of five frames (two past 2 s) — the two compute passes' timestamps, `execute`
and the wall — beside the device's own count of the frame's edges, `Counters::compute_edges`, which
this decision adds (the eight bytes ADR 0095 reads at the frame's end already held it). Each series
moves one figure: a ring of `n` edges in a 500-texel tile, a star whose edges cross a quarter of its
rows, the tile's rows, its cells, the number of tiles, and arches 9e8 units across, the shape of
ADR 6317's hand-built `huge-16.pdf` (sixteen arches: 1 909 966 edges, 4.21 s, against its 1.66 M and
4.27 s). The fit is `tools/compute-price-fit.py`, a least squares weighted by 1/time:

```sh
cargo build --release -p raster-gpu --example compute_price
WGPU_BACKEND=vulkan VK_ICD_FILENAMES=/usr/share/vulkan/icd.d/radeon_icd.json \
  target/release/examples/compute_price RADV                 # and lvp_icd.json, llvmpipe
target/release/examples/compute_price RADV --processor         # raster's processor lane
python3 -I tools/compute-price-fit.py radv.tsv                 # the lines it printed, one adapter
```

| RX 580 | edges | wall |   | RX 580 | edges | wall |
|---|---|---|---|---|---|---|
| ring | 1 024 | 3.42 ms | | tiles ×1 | 1 024 | 3.89 ms |
| ring | 65 536 | 126 ms | | tiles ×4 096 | 4 194 304 | 28.5 ms |
| ring | 1 048 576 | 1 987 ms | | arches ×1 | 110 515 | 249 ms |
| star | 262 144 | 1 169 ms | | arches ×4 | 442 196 | 978 ms |
| rows 33 / 2 001 | 65 536 | 170 / 121 ms | | arches ×8 | 920 090 | 2 030 ms |
| cells 128² / 2000² | 3 | 0.90 / 25.2 ms | | arches ×16 | 1 909 966 | 4 209 ms |

**The time follows one tile's edges, and tiles run side by side.** The count and the emit walk a
tile in one invocation and every row of the tile reads every edge (`compute.rs`), so on the RX 580 a
ring costs 1.90 µs an edge from 4 096 edges to a million, rows cost nothing up to 2 001, and 4 096
tiles of 1 024 edges take 28.5 ms where one tile of a million takes 1.99 s. A sum over a frame's fills,
ADR 6422's form, prices that frame 280 times too high and refuses a page of text. The fit, per tile:
frame 0.90 ms, **1.85 µs an edge**, 0.225 ns an edge read by a row, 2.11 ns a cell, and 9.78 µs an edge
crossing a row. Residuals: ring −1…−4 %, star −2…+1 %, arches −4…−5 %; rows +28…−27 %, cells up to
+63 % (the 4 M-cell tile past the cache), tiles up to +53 % — every one of those last three on a frame
under 170 ms. Without the crossings term the star is +38…+52 %. llvmpipe (load 85 on 32 cores): frame
37.9 ms, 0.566 µs an edge, **6.14 ns an edge-row** — its rows share the host's threads, and the deposit
follows edges × rows — and 44.8 ns a cell; rms 27 %, worst −56 % on the largest arches.

**Raster's processor lane is the other line.** Its frames moved a quarter pixel apart so that each is
rasterised: the million-edge ring in 116 ms, the sixteen arches in 69 ms — but the star in 2 548 ms,
where the device takes 1 169: the processor pays for the rows an edge crosses, the device for the
edges a row reads.

## The decision

1. **One tile's price, asked of each tile alone** (`compute/price.rs`, `TilePrice`): the RX 580's fit
   for a hardware adapter, llvmpipe's for a software one, the crossings term left out because no count
   before the flattening states it (a star is predicted at about half its time). `Options::max_tile_time`,
   one second by default, the viewer's warning bound.
2. **One count.** `edges_within` returns the count it reached, `None` past `most`. The depth cap's
   bound (`most_edges_of`) is the first answer where it alone keeps the tile inside; otherwise the
   flattening is counted against the most edges the bound leaves the tile, and stops there. A tighter
   bound from the tile's size is not sound in `f32`: a small curve at large device coordinates can halve
   to the cap.
3. **`Coverage::Compute` refuses** a frame whose tile is predicted past the bound, by
   `RenderError::TileTime`, before the tile is seated — in the walk and in the record replay, whose view
   is a new one. `viewer-device`'s `remembered` files it under `Kept::Frame`, so the arrangement is not
   asked of the device again and `render-cpu` draws it through `read_back.rs`'s refusal path, out loud.
4. **`Coverage::Cpu` declines the reroute** for such a tile where the processor is predicted sooner,
   which on both fits is every tile past the bound (110 ns an edge against 1 850 and 566): the processor's
   verdict stands either way (ADR 0090).

Sixteen arches on the RX 580 after: refused in 0.51 s under `Coverage::Compute` (most of it the winding
question's first flattening of a 9e8-unit outline) where they drew in 4.21 s; under `Coverage::Cpu`
the reroute is declined and the processor draws them in 0.10 s, eight arches in 0.07 s (2.03 s on the
device before). Four arches, 442 196 edges, still draw on the device (1.01 s), their count 14 ms of
encode. Tests in `tests/ceilings.rs`, each failing
first: a tile past the bound refused and a reroute declined, each beside a control inside it, with
verdicts that fall the same way on both fits (trap 87).

## What it costs, and what is left

The count runs for every fill of more than three curves under `Coverage::Compute`, glyphs included —
about a microsecond a glyph at reading size, not measured on the turn and launch gates' pages, which is
owed before the merge's gates read it. `FrameCost` does not yet carry the frame's edges to the
viewer's forecast (ADR 6422's point 4), and neither price sees the rows an edge crosses.
