# 2580 — A three-coloured triangle prints as bands, and a function stays the region

2026-12-07, `pdf-viewer-lane5` on main at `a1a64c4d1`: record 2559's left items.

- **Which shading a brush states, read per type (ADR 4845)**: §8.7.4.5.1 to .8 and §10.7.3 against
  ECMA-388 sections 13, 17 and 18.3. No markup row is exact; each is held to ADR 4509's quarter
  level, by re-stopping a ramp or by subdividing, and its count follows from that tolerance.
- **The three-coloured triangle (ADR 4846)**: section 17's source-over cannot sum two brushes
  without averaging them, so there is no exact statement. A colour triangle off a line is now bands
  across the direction its channels change least in (the minimum of the largest `|g · u|`, found
  among the perpendiculars to each gradient and each pair's sum and difference), each a two-stop
  brush along its middle, held to `0..=1`; width `STOP_TOLERANCE / rate` keeps it within the
  quarter level, and the count is the cross change in quarter levels whatever the size. ADR 4702's
  midpoint cuts and twelve-cut depth are gone. A page of primaries, a region before, is markup.
- **The reader (ADR 4848)** takes a convex polygon of the aliased canvas back as a fan; a corner is
  on a brush's end within a ten-thousandth.
- **The function shading (ADR 4847)**: built as leaves of the oracle's grid within half the quarter
  level of their bilinear surface, written as bands with pad margins, and measured. It cannot hold
  ADR 4448's one level: the oracle's grid is held to eight bits, so fitted to its levels a smooth
  function is a staircase that leaves one-cell leaves past the element bound, and fitted to the
  function the sum is 1.25 levels before rounding. It stays the region; the trigger is an oracle
  reading the grid at more than eight bits. The construction was not merged; ADR 4847 specifies it.
- **Tests**: `print-job` `tests/meshes.rs` `a_page_of_primaries_is_bands_at_the_clauses_colours`
  (no region; seven named points against §8.7.4.5.5's barycentric formula within 1.25 levels; a
  planted band sixteen times too wide fails it), the unit tests of the direction and the band clip;
  `tests/function_shading.rs` (the region's pixels at seven named points against §8.7.4.5.2's
  function within 1.0 level; a speckled function named).
- **CI**: `print-windows`' `gouraud-triangle` fixture in both test files, `print_fixtures` and CI's
  Windows loop (twelve documents).
- **Ledger**: no row moves (§8.7.4.5 is the renderer's; ECMA-388 has none).

**Gates.** Over `print-job print-windows`: fmt 0, clippy `-D warnings --all-targets` 0, the gnu
lint 0, rustdoc private 0; worker bins 0; nextest `-j 8` over those and `viewer-host viewer-confined
viewer-core viewer-ffi` 1 782 passed (manifest: none); conformance 0.

**Left**, in order: CI's answer on `gouraud-triangle`; an oracle reading a type 1 grid above eight
bits, which reopens ADR 4847; a large mesh of strongly coloured triangles can still pass the element
bound; RFC 0017 §3.5's shading rows still read as ADR 4424 planned them.
