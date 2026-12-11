# 2796 — A substituted program's extent written in one pass, and the 4f row's refusal read source by source

2026-12-11, `pdf-viewer-lane4`, branch `round-2796` (`main` after 2791), the PDF/A converter lane.
ADRs 6573 and 6574; ADRs 6575 to 6580 and Q2297 unused.

- **A substituted program's extent** (ADR 6573). The brief's premise, ADR 6494's "refused by the
  class's name", did not hold: the route embeds the substitute into a copy of the file's
  descriptor, and ADR 2803's settling pass converted the whole output again to write the copy's
  `hhea` extent. The copy now carries section 5.1's two answers in the pass that makes it
  (`written_over`, also in `held_descriptor`): the unstated entry from the program now in the file,
  a restatement of its designer's numbers, and a depth above zero negated. The test failed first on
  `settled: ["conformance/adheres-to-the-base-standard"]`; veraPDF 1.30.3 passes its eight outputs.
- **The class stopping the most of the 29 part 4 sources** (ADR 6574). Outright, only ADR 2748's
  ModDate row (2, stays) and Annex A.2's 4f row (28 refused, 17 by it alone) refuse any of the 87
  conversions; ADR 6301's classes refuse none. Read source by source, 26 hold no embedded file (an
  `/EF` census that fires on the other three): the refusal stands. Two hold a Screen annotation's
  clip as an embedded file and were told they held nothing; their refusal now names
  `keep-media = "attach"`. The test failed first at the refusal's type. Moved by default: none,
  all 87 exits and refused rows as on round 2791's binary. Under the named row and two
  authorisations both write at 4f and 4e; veraPDF passes the AVI file's two outputs and fails the
  QuickTime file's at its 6.9-1 (a kept clip's stream stating no `/Subtype`, which the validator
  binds only on an associated file): the validator lane's question, section 6.9 not being in the tree.
- **`drawn_through_the_intent.rs`**: process magenta through the shipped press is (230, 0, 126),
  derived with LittleCMS from `GRACoL2006_Coated1v2.icc`, relative colorimetric with black point
  compensation, to sRGB (ADR 6517's table agrees at fifteen corners; red differs by one level in two channels).
- **Ledger:** no row moved (§9.8.1, §9.8.2, §12.5.6.18, §13.2.4.2, §13.4 `implemented`). No owner
  audit file edited. `doc/pdf-a-mitigations.md`'s 4f entry names the held clip.

**Gates.** `final.sh` over `-p pdf-archive-convert` with the gates worker, `archive_corpus` and the
validator's `corpus`. A first run stopped at clippy and the Windows lint (`struct_excessive_bools` on a
fourth `bool` in `Prepared`, now a list); on the final source, stamps equal: fmt, clippy, bins, the
Windows lint, rustdoc, the gates worker, `archive_corpus` and the validator's corpus all 0; nextest
1186 of 1186, failed 0 and expected 0 against `expected-failures-current.json`; conformance 539 of
540, the one failure this paragraph's placeholder. Conformance alone is rerun on this record.

**Left, in order.** (1) Section 6.9's media type on a kept clip that is not associated: our
validator against veraPDF's 6.9-1. (2) `225188.pdf` refused at 4f on three font rows it passes at 4
and 4e. (3) ADR 6494's Type 1 and CFF extents, measured rather than stated.
