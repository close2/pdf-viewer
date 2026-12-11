# 2803 — The fonts a constructed appearance shows made part of the embedding

2026-12-11, `pdf-viewer-lane4`, branch `round-2803` (`main` after 2799), the PDF/A converter lane.
ADR 6629; ADRs 6630 to 6636 and Q2304 unused.

- **2380-V04, premise in part refuted, in part held** (ADR 6629). The planted case, a field whose `/DA`
  names a Helvetica no page shows, was already embedded by ADR 2534's second conversion, and its outputs
  pass veraPDF at 2b and 4. A whole shipped face shared by a page and a field draws the field's letters.
  The case that holds is a subset. A page shows beta in a `Times-Roman` only the Latin-Greek-Cyrillic
  pack's face draws, so the embedding cut that face to beta. The field shows ą and Ж in the same font,
  and the second conversion answered `fonts/embedded-programs-define-every-glyph-shown` with
  `NotdefGlyphGiven`. Rendered, the field drew two boxes, in a file our validator and veraPDF both pass.
  The fix: `constructed_ahead` builds section 6.3.3's and Table 224's constructions once before the
  fonts, on scratch numbering and subset names, and `pdf_archive::Survey::with_appearances` walks them
  for the fonts' survey and `to_unicode::derive` where every font a stream names is the document's.
- **That narrowing was found by the running example**: with every stream read, the invoice reported
  three faces, its free text's `/Helv` being a dictionary no rewrite reaches in the inserted stream.
- **Tests.** `a_glyph_only_a_field_shows_is_kept_in_the_subset_the_pages_ask_for` (pack, `#[ignore]`d
  without it) failed first with the fonts' survey disabled (`settled` the glyph row) and passes at 2b
  and 4; veraPDF passes both outputs and the field draws ąЖ. Two guards hold the refuted cases,
  `pdf-archive`'s `constructed_appearances` the walk; ADR 2534's page-plus-field test now settles nothing.
- **2315-E15, not built, handed over.** Carrying a source error in `Because` costs it `Copy`, and with
  it `Decision`'s. Dropping both gave 239 errors in the library before its tests: 98 `Copy` bounds,
  50+ uses after move and 40+ moves out of borrows. That is a slot of its own, planned in the handover.
- **The teaching walk.** Stages 2, 3 and 5 and the whole walk of `how-a-document-becomes-pdfa.md` were
  re-read whole and stamped: stage 2's third point gains the order and stage 3's reason why no pass
  saw the invoice's `/Helv` is corrected; stage 5 and the whole walk stand (a `final.sh` stage).
- **Ledger:** no row moved (§12.5.5, §12.7.4.3 and §9.9.2 `implemented`). No owner audit file edited:
  `annex_q_audit_tests.rs` builds a `Walk`, so the map travels as a parameter, not a field.

**Gates.** `final.sh` over pdf-archive, pdf-archive-convert and its reverse dependencies, one run on
the final source (both stamps `3c2e1bcb5307e5aa`): fmt, clippy, bins, the Windows lint, rustdoc, the
gates worker, `archive_corpus` (8 of 8), the validator's corpus, the pack test and the invoice's three
stages all 0; nextest 2985 of 2985, failed 0 and expected 0; conformance 539 of 540, the one failure
this paragraph's placeholder, so conformance alone is rerun on this record. An earlier run's fmt,
rustdoc, `editions` and out-of-tree path failures were fixed first.

**Left, in order.** (1) E15, from the handover. (2) A field whose value needs a machine face beside its
`/DR` font is left out whole (ADR 6629's residue). (3) Q2300's answer.
