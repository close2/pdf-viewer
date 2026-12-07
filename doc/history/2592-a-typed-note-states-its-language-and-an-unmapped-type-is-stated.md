# 2592 — A typed note states its language, and an unmapped type is stated

2026-12-07, worktree `pdf-viewer-lane5` on the unmerged stack of rounds 2584, 2586 and 2589.
Record 2589's left items 1 and 2, in order.

- **The viewer's save (ADR 4941)**: `ViewState::set_typing_language` is the host's statement of
  what its person types in, on the author's route; `pdfua::file_annotation` takes it and writes
  the new element's `/Lang` where what the element inherits says another or none (ISO 32000-2
  §14.9.2.2; ISO 14289-1 7.2). Only a person's own addition with a `/Contents`; without a language,
  a typed note in a document whose catalog states no `/Lang` takes the claim as
  `LanguageUndetermined`, which the part's own check had found and the save had not said.
  `attachments --lang` goes through the same filing. Tests: two in `pdfua::tests`.
- **veraPDF**: three reference-suite PDF/UA-1 files (Invoice, Form, AcademicAbstract) pass; saved
  with a free text, with and without `de-AT`, each fails 5-1 and 7.21.4.1-1 only — the claim the
  save removes and the unembedded `Helvetica` it names — and no 7.2 rule. The element states
  `/Lang (de-AT)` under an `en` catalog.
- **The statement entry (ADR 4942)**: one entry per unmapped type — the file-header requirement,
  the loss's line, the type's name and its element count — listed last; `[profile]
  unmapped-structure-type = "append-statement"` now reads; `no-data-loss` and `state-every-loss`
  take it. Of 138 PDF 2.0 samples converted under `state-every-loss`, 3 take the loss at 2b and 2u
  (8.2.4-t02-fail-c, 8.2.5.29-t01-fail-a and -pass-a); veraPDF passes all six outputs.
- **Not built**: the host's route (`Command`, the confined protocol, `viewer-ffi`, `viewer-host`'s
  preference) — those files were 2591's this batch. No typed title exists in the viewer's save.

**Left, in order.** (1) The host route for the typing language, after 2591 merges. (2) A field's
typed value and a retyped producer's note keep their element's language (ADR 4941). (3) Record
2589's left 3 and 4.

**Round 2589's PDF/UA walk** (`r2589/walk.log`, built from this worktree while this round edited
it): 526 inputs; archive 2a (a) 149 (b) 54 refused 35, 2b and 2u (a) 153 (b) 54 refused 31, 4 (a)
50 (b) 151 refused 37; (c) 0 for every operation.

**Gates.** fmt 0; clippy `-D warnings --all-targets -p pdf-model -p pdf-transform` 0;
`platform-check --lint x86_64-pc-windows-gnu` 0; the three bins 0; nextest `--lib --bins --tests
-j 8` of pdf-model, pdf-archive, pdf-transform, viewer-core, viewer-host, viewer-ffi,
viewer-confined, pdf-vfs and pdf-retrieve under `xvfb-run -a` 7214 of 7215, the one
`a_note_on_a_table_is_filed_beside_the_table` (its fixture states no catalog `/Lang`, so the claim
now goes for the language as well; updated, pdf-model's 78 `pdfua` tests 0 after), the manifest
expecting none; rustdoc of both 0; fuzz `cargo check --bins` 0; conformance 0 after `git add -N`.
