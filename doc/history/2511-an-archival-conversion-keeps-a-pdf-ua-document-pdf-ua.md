# 2511 — An archival conversion keeps a PDF/UA document PDF/UA where every rewrite is neutral

2026-12-03, worked in the worktree `pdf-viewer-lane3`, on main at `a0100d2d6`. The round built
review 2505's fix group G5-archive (P09, P10), for `doc/todo/81`. A failing test came first for
each step; all four failed on main's sources.

- ADR 4369: `archive::accessibility::bearing` classifies every `Rewrite` in one exhaustive match,
  neutral to ISO 14289 or named with what it changes. The prepared packet keeps `pdfuaid`; the
  rewriter cuts it from whatever the catalog's metadata stream is written as where a reason is
  named, including `PartNotMet` for a source that fails `pdfua::check`, and the header PDF/A-4
  writes for a part 1 claim (ISO 14289-1 section 6.1's 1.0 to 1.7). A copy is made only of a
  source whose claim is met. `Unshown::ArchivalConversion` became three typed reasons.
- P09 (ADR 4370): a photographed page takes the claim as `Unshown::PagePhotographed`. A `Figure`
  with the page's text was not written: under `text-as-image` the file states no text, and under
  `as-if-printed` one `Figure` does not restore the page's structure.
- P10 (ADR 4371): `archive::removed_structure` takes a removed annotation's object reference, the
  element left empty (an element with an `/ID` stays) and the parent-tree entry, with `/Limits`
  restated, bounded and refused by name past 2^20 elements or 256 levels.

**The gate.** `tests/pdf_ua_claim.rs` archives to 2b, 2u, 2a and 4 over part 1 and part 2 inputs,
text in an unembedded font and line art: the line art keeps part 1 at 2b, 2u and 2a and part 2 at
4; text takes it by name (the substitute face); part 1 at 4 takes it by the header; a part 2 input
at PDF/A-2 is declined on the header. New: `tests/archive/pdf_ua.rs` (P09, P10).

**Evidence** (veraPDF 1.30, outside the tree). The 141 UA-1 `pass` samples of veraPDF-corpus to
2b, 2u, 2a and 4, and the 54 UA-2 to 4. Kept: 94, 94, 91 and 0 of UA-1 (98 removed at 4 by the
header), 54 of 54 UA-2; one UA-1 removed as `PartNotMet` at each level 2; the rest declined on
ordinary ISO 19005 rows. All 333 kept outputs pass veraPDF's PDF/UA profile and their PDF/A
profile, as their inputs pass PDF/UA; the hand-built fixtures' outputs pass both too.

Ledger: §14.7.5.3 and §14.7.5.4 stay `implemented` and name the new code and test.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-transform, viewer-core,
pdf-vfs, viewer-host and viewer-ffi 0; nextest of pdf-model, pdf-transform, viewer-core and
pdf-vfs `--lib --bins --tests` 0 (5721 passed; the manifest expects no failure); rustdoc `-D
warnings --document-private-items` of pdf-model and pdf-transform 0; `fuzz` `cargo check --bins`
0; `cargo test -p conformance --no-fail-fast` 0 after `git add -N`.
