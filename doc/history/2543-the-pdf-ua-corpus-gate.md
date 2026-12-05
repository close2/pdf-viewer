# 2543 — The PDF/UA corpus gate, and the five things it found

2026-12-05, worked in the worktree `pdf-viewer-lane4`, on main at `3b7dd489a`. `doc/todo/81`
section 4 step 2: every operation over the PDF/UA corpus keeps the claim or names the loss.

- ADR 4581: `pdf_ua_claim.rs` gains the corpus walk over `tools/places.sh`'s new
  `PDF_UA_SAMPLES` (526 files: the reference suite, techniques-for-accessible-pdf, veraPDF's
  `PDF_UA-1` and `PDF_UA-2`; nothing committed). 246 inputs are read as meeting their part by
  both `pdfua::check` and veraPDF 1.30.3; each goes through the fixture gate's sixteen operations,
  and every kept output goes through veraPDF too. First reading: 158 outputs in the third outcome.
  Now none: split 295 kept, 129 named; merge 218 kept, 28 refused; rotation, optimise, redaction
  and plain attachment keep all 246; the archive keeps or refuses, PDF/A-4 naming 144 losses.
- ADR 4577: part 1 section 7.4.2's heading sequence (129 split pieces starting at `H2`, veraPDF
  7.4.2-1). `check` reads it; `split` settles per piece and `merge` asks it of what it carries.
- ADR 4578: a form XObject's `/StructParents` is restated (veraPDF 7.1-3 on `7.20-t02-pass-a`).
- ADR 4579: `/MarkInfo`'s flags are resolved (`/Marked 42 0 R` read as unmarked).
- ADR 4580: a widget's field `/TU` is its alternative description (§14.9.3); ten inputs veraPDF
  passed and we failed. veraPDF agreed with the clause; our reading was too narrow.
- ADR 4582: a title or an annotation `/Contents` written where the catalog states no `/Lang`
  takes the claim by name (veraPDF 7.2-33 and 7.2-24, 18 each).
- Six fixtures in `pdf_ua_claim.rs`, one per finding. The Marked and widget ones were run
  against the old code and failed; the others name variants the old code lacked.
- Left, for step 3: (1) `update InsertPages`/`ReplacePage` always drop the claim (233 each) — the
  update carries no structure; (2) a plan could carry the language a person typed in, so ADR
  4582's loss becomes a `/Lang`; (3) 209 inputs veraPDF fails and our check passes are the
  check's coverage (7.2, 7.4.4, 7.21, 8.4.4 …), worth a rule each where a writer can break it;
  (4) the archive refuses 142 to 145 inputs per PDF/A-2 level, unexamined here; (5) the lossy
  image pass, attachment removal and ADR 4219's fresh copy are not yet operations of the gate.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model and pdf-transform 0; `cargo
build -p pdf-sandbox --bins` 0; nextest `--lib --bins --tests -j 8` of pdf-model, pdf-transform,
pdf-archive, viewer-core, pdf-vfs and viewer-host under `xvfb-run -a`: 6760 passed, 28 failed —
one new fixture that read the split's pieces in arrival order (written in parallel; it now sorts
them) and 27 viewer-host media tests finding no `pdf-media-worker` or `quorra-sound`, all 55 of
those binaries passing once both were built; the manifest expects none. rustdoc 0; `fuzz` 0;
`cargo test -p conformance --no-fail-fast` 0 after `git add -N`, its first run having failed on
two unattributed blockquotes, a `par_iter` walk (now `own_threads::map`) and the walk's missing
§2 line, which `tools/state.sh writer` now runs.
