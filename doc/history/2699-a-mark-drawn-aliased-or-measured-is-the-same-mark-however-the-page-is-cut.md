# 2699 — A mark drawn aliased or measured is the same mark however the page is cut

2026-12-10, `pdf-viewer-lane3`, `round-2699` on main `fa009a5a7`; record 2695's left; ADRs 5797, 5798.

- **Anti-aliasing switched off by request (ADR 5797).** Premise first: `aliased_past_the_range.rs`'s
  page drawn 3 000 wide with anti-aliasing off differed from itself whole in 12 of 12 strip
  divisions and 18 of 18 windows; 40 000 wide, 12 of 12. Every mark `scan` draws aliased now goes
  through `scan::aliased`; the three `…_drawn_aliased_by_request` tests failed first as above, and
  after, none. **Price**, callgrind instructions per draw, ISO 32000-2 p. 101 at 150 dpi, aliased,
  main | after: whole 192.0 M | 249.1 M (+29.7%; 266.6 M before two reductions), a 600 × 500
  window 39.6 M | 50.3 M (+27%). No host path asks for an aliased render.
- **`evince-1013-0`'s 12 pixels (ADR 5798).** Bisected over the display list to one stroke a unit
  wide curving across 21 000 pixels; alone, one pixel 560 columns inside a window at 27 202. Not an
  edge: `crate::area`'s region began at the window's edge, so a row's `f32` running sum began there,
  and a crossing over the right edge was split. The region now starts at the mark's own column on
  the page (columns left of the surface summed, not written) and a crossing past the right edge is
  spread by its own ends. **Failed first**: `a_curve_far_along_the_page.rs`, 2 of 4 windows; after,
  none. The document at 1:1: that window 12 → 0; strips at 3 and 7 and the other windows 0 → 0,
  anti-aliased and aliased. Price, anti-aliased, same page: whole 442.3 M | 445.9 M (+0.8%), the
  window 93.7 M | 94.6 M (+1.0%).
- **`poppler-57-0`'s 4 pixels** at 0.25: unchanged by both (strips 0, windows 0, 0, 4); one to two
  levels per channel unevenly, so a composition, not a coverage; its bisect (~180 s a draw under
  this load) was stopped unfinished. Left.
- **§10.7.4 by sentence.** Item 1 closes no sentence: "painting any pixel whose half-open square
  region intersects the shape" is still departed — anti-aliased, a pixel at its area (1); aliased,
  by request or past the range, at its centre, inside (1) (ADR 5767). The area sentence (2), the
  reduced image's averaging (3) and the retracing subpath stand; the note's "still takes the
  library's converter" replaced, ADR 5798 added, four tests added.
- **Trap**: a shallow mark's crossing runs hundreds of columns, so a window's edge sets the
  arithmetic of pixels far inside it: "away from every cut" means from every crossing's.

**Gates.** One run of `final.sh` on the final source (stamps equal), `-p render-cpu`: fmt 0; clippy
0; Windows lint 0 (added); worker bins 0; nextest 316 of 316, audit difference 0 against 0; rustdoc
0; conformance exit 100 on this record's own Gates line, fixed, then `records` 0. Walks (added: the
measured converter changed): `turn_path` exit 101, one GPU step at low clocks under load;
`launch_path` 101, timings under load and four `frame_kinstructions` past their bands, which an
A/B with main's three `render-cpu` files puts on main (`xfa_filled_imm1344e` 3 430.247 | 3 430.168).

**Ledger**: §10.7.4 `departed` before and after; no owner audit file edited. **Left**:
`poppler-57-0`'s 4 pixels (bisect, then the construction); Q2196 and record 2695's patch.
