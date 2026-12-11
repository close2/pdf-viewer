# 2799 — A font row's answer made whatever another row refuses, and a Type 1 program's extent asked

2026-12-11, `pdf-viewer-lane4`, branch `round-2799` (`main` after 2796), the PDF/A converter lane.
ADR 6597 and Q2300; ADRs 6598 to 6604 unused.

- **`225188.pdf` refused at 4f on three font rows** (ADR 6597). The premise held. On main the three
  rows are `stated` at 4 and 4e and refused `not-built-yet` at 4f, with `settled` empty at all three.
  ISO 19005-4 sections 6.2.10.4.1, 6.2.10.6 and 6.2.10.9 bind every conforming file and name no
  flavour, Annex A.2 adds only the EmbeddedFiles key, and the validator fails the three rows at every
  flavour. The converter misread. ADR 2520's third bound skipped the `cmap` restatement wherever the
  table refuses another failed row by name, and reported the skipped rows `NotBuiltYet`. Its test was
  a table lookup, which `keep-media = "attach"` answering Annex A.2's row does not change, so a page
  with a restated font and a kept clip was refused at 4f by its font row alone. The skip,
  `CMAP_NOT_PREPARED` and `answers_nothing` are removed. Three tests failed first on that refusal:
  the part 2 test that held the skip, now holding the opposite; the three flavours; the kept clip at
  4f, whose output veraPDF 1.30.3 passes at 4f. Of round 2791's 29 part 4 sources at 4, 4e and 4f,
  one of the 87 conversions moves: `225188.pdf` at 4f, now refused by Annex A.2's row alone. On that
  file at 4f, peak memory rises by about 1.4 MiB and time stays within the noise.
- **A Type 1 or bare CFF program's extent** (Q2300). Table 120's Descent is fixed by the outlines,
  while its Ascent excludes accented glyphs that no clause enumerates. A measured extent is not
  `Mechanical`, because nobody stated the number, and it is not a loss, because nothing is taken
  away. It would be `Stated`, which A48 grants to what the standard defines, and the Ascent is that
  only in part. A `qpdf` census of 603 files finds none the class stops. Q2300 offers four options
  and suggests refusing as now. Nothing is built.
- **The teaching walk.** Stages 2, 3 and 5 and the whole walk of `how-a-document-becomes-pdfa.md`
  rest on `prepare.rs` and `decision.rs`, and each was re-read whole. Stage 2's third point now says
  that each construction is made for its own rows whatever another row decides; the other three
  stand as written.
- **Ledger:** no row moved (§9.6.5.4 and §9.8.1 `implemented`). No owner audit file edited.

**Gates.** `final.sh` over `-p pdf-archive-convert` with the gates worker, `archive_corpus` and the
validator's `corpus`, one run on the final source (both stamps `896ce2923ac85500`): fmt, clippy,
bins, the Windows lint, rustdoc, the gates worker, `archive_corpus` (8 of 8) and the validator's
corpus all 0; nextest 1188 of 1188, failed 0 and expected 0 against `expected-failures-current.json`;
conformance 539 of 540, the one failure this paragraph's placeholder. Conformance alone is rerun on this record.

**Left, in order.** (1) Section 6.9's media type on a kept clip that is not associated (round 2796's
first item). (2) Q2300's answer.
