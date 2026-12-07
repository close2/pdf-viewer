# 2584 — A shaded glyph prints as its path, and RFC 0017 section 3.5 is the writer

2026-12-07, `pdf-viewer-lane5` on main at `80cace3f7`: record 2580's left items and Windows CI run
47771875350.

- **The defect CI found (ADR 4877)**: `pattern-text.pdf` printed its text and none of its 1 389
  inked pixels; Microsoft Print to PDF drops a gradient brush in `<Glyphs.Fill>` as it dropped
  `ContextColor` (ADR 4745). A shaded glyph is now the `<Path>` with the brush a path takes, beside a
  run with no `Fill` — ECMA-388 section 12.1: "If the Fill property is not specified, the <Glyphs>
  element has no visible effect" — which keeps the text. The reader reads such a run as text and
  refuses a brush-filled one. No probe: the driver's own log names the cause.
- **The review** (`doc/reviews/2584-rfc-0017-section-3-5-against-the-writer.md`): eleven rows right,
  fifteen stale (zero-width line, mixed mitres, non-isolated groups, luminosity masks and transfer
  functions were planned as constructions and are regions or the page; the shading rows were ADR
  4424's plan), seven omissions. RFC 0017 section 3.5's table and its fallback paragraph are
  restated as the writer is, row by row with ADRs.
- **Bands shared no points (ADR 4878 point 4)**: `within_band` clipped twice, so two neighbouring
  bands computed their common crossing from different endpoints, a unit in the last place apart, and
  on the aliased canvas a pixel centre between them was no band's. Each crossing is now computed on
  the triangle's own edge.
- **The mesh budget (ADR 4878)**: a tenth of the page became Table 18–1's page count; a page past
  it gives up its largest meshes as regions until it holds, and is written again; no coarser band,
  since the quarter level is the whole of what check 3 leaves. The spool stays ADR 4709's.
- **Tests, each failed first**: `gradients.rs`
  `a_shaded_glyph_is_painted_by_its_path_and_its_run_states_the_text_unpainted`; `meshes.rs`
  `a_mesh_past_a_tenth_of_the_pages_elements_is_bands_while_the_page_holds` (a region, then a white
  pixel 237 levels off) and `meshes_past_the_page_together_give_up_the_largest_as_its_region`. Two
  tests of ADR 4746's construction now read the path's brush and one run.
- **CI**: the Windows loop's comment states the construction; `pattern-text`'s line and ink checks
  are unchanged and are the reading.
- **Ledger**: no row moves (the XPS writer has no row).

**Gates.** Over `print-job print-windows`: fmt 0, clippy `-D warnings --all-targets` 0, the gnu
lint 0, rustdoc private 0; worker bins 0; nextest `-j 8` over those and `viewer-ffi viewer-confined
viewer-host viewer-core` 1 791 passed (manifest: none); conformance 0.

**Left**, in order: CI's reading of `pattern-text` (line and ink); the constructions section 3.5
still names unbuilt (thinnest line, mixed mitres, non-isolated `Normal` groups, luminosity masks,
transfer functions on opaque pages); T-junctions between triangles of one mesh (ADR 4878's
consequence); a Windows fixture of a mesh past the old tenth.
