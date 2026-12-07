# 2595 — An affine transfer, dashed and curved mitres and a mesh's shared sides print as markup

2026-12-07, `pdf-viewer-lane4`, branch `round-2595` on rounds 2587, 2590, 2585, 2586, 2589, 2591,
2592 and 2588. Record 2586's Left, each where the statement is exact or bounded.

- **ADR 4965**, census and build: of the corpora's 100 376 files (41 038 opened past a byte
  filter), ExtGState transfers are 25 941 identity, 62 other and 20 affine in 8 files (six the
  negative); soft masks' `/TR` 3 820 affine in 143. Affine meant every value at `i/255` within half
  a level of the line through its ends. ADR 4897's "the page's default alike" cannot hold, the
  default being the identity; the exact condition is every mark under the map, solid and opaque,
  and the paper white under it or covered at every job pixel. One corpus page qualifies
  (GHOSTSCRIPT-696008-0). Built: each solid colour taken through the map.
- **ADR 4966**, built: a dashed or curved mixed mitre is the outline the oracle fills, by its own
  calls — the dasher then the stroker, the folding pieces (`render_cpu::folding_stroke_outline`,
  now public), or the bevelled outline and the wedges. A zero dash or a pattern past the bound
  stays `MitreLimit`.
- **ADR 4967**, built: a mesh's bands are planned first and every side states every point any
  triangle cut it at, in a fixed order, so neighbours share end-points [S11.5].
- Tests, each failed first: `meshes.rs` (24 squares, 33 paper pixels on the diagonals before),
  `stated_constructions.rs` (dashed, curved, folding mitres; the inverted page; two that stay the
  page), `figures.rs`' unit test telling the three mitre routes apart.
- RFC 0017 §3.5's mitre, mesh and transfer rows restated.

**Gates.** Over `print-job print-windows viewer-ffi viewer-confined viewer-host viewer-core
render-cpu`: fmt 0, clippy `-D warnings --all-targets` 0, the gnu lint 0, worker bins 0, rustdoc
private 0; nextest 2 115 of 2 115; conformance 0 after this.

## Trap

A page that ends inside a job pixel leaves paper in its last column and row however the first fill
covers the page: an exactness argument about paper is about the raster's pixels, not the page box.

## Left

Transfers over images, shadings and groups; soft masks' negative `/TR` (ADR 4896's route); a corner
of one mesh triangle on another's side.
