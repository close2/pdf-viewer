# 2399 — A redaction reaches a direct page and removes the signatures it breaks

A fix round on main at `bda5c0f91`, in the worktree `pdf-viewer-audit`. It took the redaction
findings of reviews 2387 (Y01, Y13–Y20) and 2391 (Y04, Y05). Each got a test in
`crates/pdf-transform/tests/redact.rs` (Y17's in `tests/verbs.rs`), and each test was run against
the tree without the fix and seen to fail before the fix went in. ADRs 4035–4038 record the
decisions.

- **Y01 (ADR 4035).** A page stated directly in `/Kids` and carrying `/Redact` is refused by name.
  By A1188's default, no file is written.
- **Y19, Y20 (ADR 4036).** `redact` removes signatures as `optimize` does: every signed field
  loses its `/V`, the catalog loses `/Perms`, and Table 225's bit 2 is cleared. Each removal is
  named. The output keeps the source's `/ID[0]`.
- **Y15 (ADR 4037).** The search for copies elsewhere now reads every object the catalog reaches.
  The depth bound counts only direct nesting, and long paths keep their end.
- **Y14 (ADR 4037).** A font only the region used that cannot be stripped from this page alone
  is named in a warning. Such a font sits in a form's, an inherited or a shared resource
  dictionary, or is a Type 3 font. Stripping it everywhere is left.
- **Y13 (ADR 4038).** The finding's premise did not hold when tested. The `/RO` draws the page's
  copy of the edited form, not the original. What the test did find was a false 2324-D16 warning:
  `undrawn` counted the `/Redact` annotation as drawing the original. It no longer does.
- **Y05 (ADR 4038).** A direct shading or pattern that a resourceless form drew under the region
  is no longer replaced in the page's resources when the page also draws it outside the region.
  Such draws are recorded at `sh`, at painted paths and at kept glyphs.
- **Y04.** Ancestors lose `/Alt`, `/ActualText` and `/E` on the whole-loss path as well.
- **Y16.** A repeated tiling cell's paths are kept only where some tile lies clear of every
  region.
- **Y17.** `--partial-output` with `-o -` is a usage error.
- **Y18.** A cleared image drops `/PtData` and keeps `/Measure`.

Found and left: a tiling cell's walk inherits the parent's pattern colour. Table 74's
`/PaintType` 1 and §8.7.3.1's step b start a cell from the graphics state that opened the parent
stream, so a cell path with no colour operator of its own is refused by name. A signed field already restated by ADR 3947 keeps its `/V`.

**Gates.** Over `-p pdf-transform -p pdf-model -p conformance`: fmt 0, clippy `-D warnings
--all-targets` 0, `pdf-sandbox --bins` 0, nextest `--lib --bins --tests` 5266 of 5267 (the one
failure was this record's missing gates paragraph, rerun 0), rustdoc of `pdf-transform` 0, and
`cargo test -p conformance` 0 (486 passed), and `cargo check --bins` in `fuzz/` 0.
