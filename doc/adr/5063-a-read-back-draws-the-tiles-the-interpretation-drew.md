# 5063 — A read-back draws the tiles the interpretation drew

Session 2607. Status: **accepted**. Refines ADRs 4981, 4983 and 5045's reader; moves ADR 0810's
`reach.rs` to `pdf_render::lattice_reach`. ISO 32000-2 §8.7.3.1; ECMA-388 sections 13.4 and 18.7.

## Context

A confined print of a page with a line filled with a six-point tiling at 150 dpi (a step of 12.5
device pixels) read back 38 levels off, and a lone `F` 56: one row of edge pixels inked a quarter
more than the oracle. The oracle copies only the sites its scan of the glyph's interior keeps
(`reach.rs`, ADR 0810) — the `F`'s twelve of its hull's twenty — while the reader drew every tile
the hull reached. A tile the interior never reaches still lies in the anti-aliased boundary pixels
of the region's clip, where its coverage times the clip's composites as ink the geometry does not
state. A stroked `S` whose top lay on a lattice row read back 15 levels light for the converse: the
oracle's span keeps one cell past the hull on each side (`lattice::span`, ADR 0169), the reader's
did not, and a stroke's tiles are shaped after they are drawn, so that cell inks the edge pixel.

## Decision

`reach.rs` moves to `pdf-render` as `lattice_reach::Reach`, unchanged; `pdf-model` asks it as
before, and `xps::read` asks it of a brushed fill's region in the brush's space, with the
viewport as the cell box — the box the writer states for `/BBox`. Narrowing it to what a tile
draws dropped tiles whose marks lie in an edge pixel the oracle inks (`tiled_glyphs`' code-2 and
small-step cases, 39 and 103 levels). The reader's span is the interpretation's: from one cell before the hull's
first to one after its last. Measured: the `F` and the line within one level, the `S` within one.

## Consequences

`viewer-core`'s `tiled_glyphs_at_a_fractional_device_step_read_back_within_the_placed_bound`, and
`viewer-confined`'s confined round trip of a tiled page at 150 dpi, which failed before.
