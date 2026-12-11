# 6422 — A frame the device takes is priced by its predicted time, from the count that admits it

Session 2777. Status: **deferred** — the design is decided here and its build waits on a measured
price (the section on what is owed). `CLAUDE.md` principle 2 (the device draws every frame it is predicted to draw inside the
warning bound; past it the lane with the smaller prediction draws, said out loud); ADRs 1831 (the
lanes priced for that bound), 6317 (neither the device's byte price nor the path-edge bound is a time
price); raster's ADRs 0081 (the compute lane) and 0090 (the hybrid); traps 87 and 94.

## What is unpriced

- **The hybrid's reroute.** Under `Coverage::Cpu` with `compute_assist` (on for a hardware adapter),
  `assisted` in `raster/crates/raster-gpu/src/encode/fill.rs` sends a fill too crowded for the atlas
  to the device's compute route when `compute_takes` and `processor_would_flatten` agree. The host
  charges the tile and the accumulator's `(w + 1) · h · 4` bytes; the device counts the edges and
  refuses past `max_frame_bytes` at 16 bytes an edge (`ComputePersist::price`). Nothing charges time:
  `huge-16.pdf`'s 1.66 M edges cost 4.27 s there on the RX 580 (ADR 6317's table).
- **`Coverage::Compute`**, the lane a moved view of a hardware adapter takes: `fill_compute` for every
  solid fill, under the same byte price and no processor beside it inside raster.
- **The viewer's forecast.** `forecast_at` in `crates/viewer-device/src/renderer/lanes.rs` prices a
  frame by its commands — `DEVICE_SEED` 187 ns, `PROCESSOR_SEED` 120 ns a command until a lane has drawn
  the arrangement — against `viewer_host::drawing::WARN` (1 s). A page of one command and 1.66 M edges
  is predicted at 187 ns. From the second frame of an arrangement the measured price moves it to the
  processor; the first frame, and the first after each new arrangement, pays the 4.27 s.

## The design

1. **One count, made by the function that admits the fill.** `edges_within` (raster's
   `raster/flatten.rs`) already walks a path's flattening against `MOST_PATH_EDGES`; it returns the
   count it reached (`None` past the bound), `processor_would_flatten` reads whether there is one, and
   the price reads the number. `most_edges_of`, the depth cap's bound, stays the cheap first answer and
   is the price wherever that upper bound is already inside the time budget. No second reading of the
   rule computes the figure the decision is made on.
2. **A predicted time per frame on the encoder.** Each fill the compute route takes adds
   `edges · edge_ns + cells · cell_ns`, the cells being the accumulator the host already charges in
   bytes; each lane's two prices are seeded by a measurement on this machine, as ADR 1831 seeds its
   per-command prices, and a frame's sum is a figure the frame states before the device draws it.
3. **ADR 1831's rule, asked where the size is known.** A frame predicted inside `WARN` draws as now.
   Past it, under `Coverage::Cpu`, the reroute is declined for a fill raster's processor lane is
   predicted to draw sooner — the hybrid's own contract, invisible except in time; under
   `Coverage::Compute`, which has no processor inside raster, the frame is refused by a typed
   `RenderError` beside `FrameBudgetExceeded` and `PathEdges`, filed under `Kept::Frame` by
   `remembered` so the arrangement is not asked of the device again, and drawn by `render-cpu` through
   `read_back.rs`'s refusal path, which says so in the title and on the terminal. A variant left out of
   `remembered`'s arm would be asked of the device on every frame.
4. **The forecast learns edges.** `render_raster::FrameCost` (`present.rs`), which already reports
   `outline_segments` after a draw, carries the frame's compute edges, and `Costs` prices them per lane,
   so a new arrangement is predicted from its edges as well as its commands.

## What is owed before any figure is chosen

ADR 6317 left this "measured against a zoom frame's latency before any figure is chosen", and that
stands: (a) the compute route's time per edge and per cell on the RX 580 and on llvmpipe, from fills of
known count — 4.27 s over 1.66 M edges is 2.6 µs an edge, far above a device's cost per edge, so the
term that dominates may be the rows each edge crosses or the cells, and the model's terms are chosen
by that measurement rather than assumed; (b) raster's processor lane on the same fills (4.71 s on
`huge-16.pdf`); (c) `render-cpu` on them — it drew `huge-64.pdf` in 0.09 s, so it may be the faster lane
for exactly these pages, which the rule then sends there out loud; (d) the turn and launch gates'
pages, so that the price refuses nothing they draw today. `huge-16.pdf` and `huge-64.pdf` are
ADR 6317's hand-built pages and are not in the tree; the measurement builds them again.

Tests owed: a fill past the predicted bound declined (`Coverage::Cpu`) and refused (`Coverage::Compute`),
each failing first, with a control inside the bound drawn; the same verdict on llvmpipe and on the
RX 580 (trap 87); the refusal said in the title and on the terminal.

## Why it is not built in this round

It needs (a)–(d) on the RX 580 under the GPU lock, a refusal that crosses `raster-gpu`,
`render-raster` and `viewer-device`, and its tests in `raster-gpu/tests/ceilings.rs`: more than the
slot left after ADR 6421, and the brief's terms were to build it only if small.
