# 2783 — A compute tile priced by its own edges, and refused or declined past a second

Lane 7, normal bottom-up, in `pdf-viewer-lane7` (`main` at `82ab24734`). ADR 6422's two items.

**Measured (ADR 6469).** A new example, `compute_price`, fills one tile or many under
`Coverage::Compute` and prints device timestamps beside the device's own edge count, now
`Counters::compute_edges`. On the RX 580 a tile's time is linear in its own edges (1.90 µs an edge,
a ring from 4 096 to a million; 2.20 µs for arches halved to the depth cap), rows are free up to
2 001, and tiles run side by side: 4 096 tiles of 1 024 edges take 28.5 ms, one tile of a million
1.99 s. So ADR 6422's sum over a frame's fills was the wrong form, by 280×. Fit per tile: 0.90 ms,
1.85 µs an edge, 2.11 ns a cell; ring −1…−4 %, star ±2 % and arches −5 % once a term for edges
crossing a row is in; llvmpipe follows edges × rows (6.14 ns), rms 27 % under load 85. Raster's
processor lane is the other line: the million-edge ring in 116 ms, the star in 2.5 s.

**Built.** `edges_within` returns its count. `TilePrice` (`compute/price.rs`) per adapter class,
`Options::max_tile_time` (1 s): the depth cap's bound first, else the count against the edges the
bound leaves the tile. `Coverage::Compute` refuses by `RenderError::TileTime` (walk and record
replay), filed under `Kept::Frame` so `render-cpu` draws it out loud; `Coverage::Cpu` declines the
reroute where the processor is predicted sooner. Huge-16's shape on the RX 580: compute lane
4.21 s → refused in 0.51 s; hybrid → processor, 0.10 s. Four tests in `ceilings.rs`, failing first.

**Ledger and walks.** No clause is touched; no row moves.

**Gates.** `final.sh` over `-p raster-gpu -p viewer-device`, with pdf-model's `corpus`,
`raster_golden` and `drawn_while_read` (gates profile) and fuzz (public types changed), stamps
equal: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (902 of 902), audit difference failed 0
expected 0, doc 0, conformance 0, corpus 0, raster_golden 0 (held 974, moved 0), drawn_while_read 0,
fuzz 0. A first run's clippy and windows 101 (two functions past 100 lines) were fixed before it.

**Left, in order.** (1) The count's host cost on the turn and launch gates' zoom pages (about a
microsecond a glyph of more than three curves under `Coverage::Compute`), and a cheaper sound first
answer if it shows. (2) `FrameCost` carrying the frame's edges to the viewer's forecast (ADR 6422
point 4). (3) The rows an edge crosses, which both prices miss (the star).
