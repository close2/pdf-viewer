# 2589 — A font nothing shows takes its map from the encoding, and a value type is held to its schema

2026-12-07, worktree `pdf-viewer-lane5` on the unmerged stack of rounds 2584 and 2586. Records
2561, 2576 and 2581's left items, in order (`doc/todo/81`).

- **Symbolic TrueType at 2a and 2u (ADR 4917)**: a font no operator shows, whose removed
  `/WinAnsiEncoding` was its exemption from ISO 19005-2 section 6.2.11.7.2, is given the
  `/ToUnicode` that encoding states by §9.10.2's second method; the clause asks a map over the
  glyphs the file references, and none is referenced. Fixture failing first (refused at 2u with the
  source reverted); its 2b and 2u outputs pass veraPDF.
- **Value types (ADR 4918)**: `metadata/extension-property-value-types-are-defined` is checked —
  a type the XMP Specification defines (by name, as an array, as a choice of a simple type,
  `Lang Alt`) or one the same schema description defines. Its remedy is the container row's cut
  under `metadata-property`. The veraPDF corpus comparison reads 0 over, 0 missed at 6.6.2.3.3;
  the converter fixture's output passes veraPDF.
- **Profiles (ADR 4919)**: a `[profile] unmapped-structure-type` key; `as-shown` and
  `as-if-printed` take the loss, the rest leave it refused, and `append-statement` is an error
  because the appended page lists no entry for it.
- **Not built**: the viewer's save stating the host's language (ADR 4719's left). It reaches
  `pdf-model`'s `view::writing` (`Saving`, `file_additions`) and `pdfua::filing::file_annotation`
  besides `viewer-core`'s save; this round's context went to the first three.

**Numbers.** All 526 PDF/UA samples, nothing authorised (corpus probe, before → after): 2a 165
→ 152, 2u 119 → 105, 2b 97 and 4 110 unchanged, none newly refused; veraPDF passes all 27 newly
converted outputs (`scratch/agent/r2589/vera-newly.txt`).

**Left, in order.** (1) ADR 4719's viewer save: `viewer_core` hands a host language to
`pdf_model::view::Saving`, which writes `/Lang` on the element `file_annotation` files a typed
annotation under and `SetInformationIn`'s shape for a typed title (ADR 4603's two places). (2) A
statement-page entry for `unmapped-structure-type`, then `no-data-loss` and `state-every-loss`
answer it. (3) A shown symbolic font whose removal forfeits the exemption (none in the corpora).
(4) Q2079; the embedded PDFs (A55).

**Gates.** fmt 0; clippy `-D warnings --all-targets -p pdf-archive -p pdf-transform` 0;
`platform-check --lint x86_64-pc-windows-gnu` 0; the three bins 0; nextest `--lib --bins --tests
-j 8` of pdf-archive, pdf-transform, pdf-vfs, viewer-host, viewer-ffi, viewer-core,
viewer-confined and pdf-retrieve under `xvfb-run -a` 0 (3829 passed), the manifest expecting
none; rustdoc of both 0; conformance 0 after `git add -N`; no public type changed, so no fuzz.
