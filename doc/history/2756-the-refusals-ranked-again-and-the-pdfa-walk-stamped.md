# 2756 — The refusals ranked again, and the PDF/A walk stamped

Lane 4, the PDF/A converter, in `pdf-viewer-lane4` on branch `round-2756` (`main` after 2749).

**The ranking (ADR 6253).** Round 2721's method was rerun on this base. It is a copy of
`tools/archive-cross-check.py <work> --stage convert`, with `--report=json` added to each
conversion. Round 2721's `rank.py` and round 2728's `auth.py` then count the reports, over both
corpora at six targets. The outright classes rank as in ADR 5974, since rounds 2721 to 2749
answered authorise-only classes.

**The five outright classes, read source by source against their clauses. Sources moved: none.**
- **Part 2's `file-header`.** veraPDF part 4 and UA-2 fixtures, `%PDF-3.n` files (ADR 2692), and
  two `pdf20examples` files. One has a page output intent with its own profile; the other has
  `/UseBlackPtComp /ON`. Neither is a restatement (ADR 4718), and part 4 admits them all.
- **The 4/4e Information dictionary.** 27 real files state a key Table 349 does not define.
  `carry` writes all 27, and veraPDF 1.30.3 passes them at 4. But its namespace is this project's,
  not the standard's, so whether a run with no profile carries is **Q2257**. The other two are
  ADR 2748's disagreeing ModDate.
- **Configuration names.** Acrobat's `/D` has no `/Name`, and A48 forbids supplying one; ADR 1952's
  `name-template` is the operator's route.
- **Appearance dictionaries.** Fixtures only: the fence, or a button whose states the file never
  names.
- **`to-unicode-values-are-usable`.** The one real file has `Identity`-ordered composite fonts,
  which §9.10.2 gives no route for.

**The walk (G4-pdfa).** `doc/teaching/how-a-document-becomes-pdfa.md` was re-read whole. Two Sonnet
passes found candidates, and each was checked in the code.
- Crate names are now `pdf-archive-convert`, and the library entry is `convert`, not `apply`.
- Stage 1: `Kind`'s five words, and the profile's three invoice sites (W30).
- Stage 2: the nine `met_by_*` passes. Stages 3–5: `recorded` and `settled` are fields.
- Counts are 147, 155 and thirteen. Every Maintenance note names its files by full path.
- *Run it* gained the `--report=json` run, and every run holds, with veraPDF at 2b.
- The walk is out of `UNSTAMPED`, with all six stages stamped. **Ledger:** no row touched.

**Gates.** One `final.sh` over `-p pdf-archive-convert -p conformance`, plus `archive_corpus`:
fmt 0, clippy 0, bins 0, nextest 0 (1690 passed, 24 skipped; failed 0 against the manifest's 0),
`archive_corpus` 0, rustdoc 0, conformance 0 (535 passed). Both stamps were equal.

**Left, in order.** (1) Q2257's answer, which moves 27 sources at 4 and 4e. (2) The first
authorise-only classes: properties-use-known-schemas (A2229) and flags-entry-present (A448).
