# 2805 — A code a Type 1 program leaves to its fill selects `.notdef` by name, and no unchecked row's reason has lapsed

2026-12-11, `pdf-viewer-lane5`, `round-2805`, the validator lane. Round 2802's left item 1, and the next unchecked
row; ADR 6645; ADRs 6646 to 6652 and Q2306 unused. Parts 1 and 3 are not a target (A60) and are not carried.

- **The fill's name** (ADR 6645). §9.6.5.2 makes a Type 1 font's built-in encoding the program's own array, and the
  Adobe Type 1 Font Format fills it with `.notdef` before assigning. `Program::code_to_glyph` now gives each slot the
  code table leaves empty the name `read-fonts`' `Encoding::glyph_name` reads there, so `selected_glyph_name`
  answers `.notdef` for the fill; the code table is untouched (ADR 2956). **The brief's premise was half right**:
  section 6.2.11.8's row did not report the show either, since `notdef_reference` read the table alone. It now also
  asks the selected name where the table holds no glyph, so one reading answers both rows. The test
  `a_code_the_program_encoding_leaves_unset_selects_notdef_by_name` failed before on the name, then on the reference.
- **veraPDF 1.30.3 beside, on a planted Type 1 file** (ADR 6645 builds it): both fail 6.2.11.7.2 at 2u, veraPDF
  through its test 2; veraPDF misses 6.2.11.8, whose `.notdef` the program's own bytes write. The controls agree. Two
  older disagreements stay: our 6.2.11.4.1 counts `.notdef` undefined; veraPDF's 6.2.11.5 compares its width, ours nothing.
- **The unchecked rows of parts 2 and 4: 22, and every reason still holds**, so none was judged.

| rows | reason, and why it holds |
|---|---|
| `fonts/font-programs-conform-to-their-own-specifications` | no sfnt, CFF or Type 1 validator: `pdf-font` parses to draw, and no format text is in `doc/` |
| `graphics/destination-profile-…`, `icc-profiles-conform-to-a-permitted-edition`, `…-the-version-they-name` | ISO 15076-1:2010 is still the preview; ICC.1:2003-09 is absent |
| both `metadata/xmp-packets-…`; `metadata/schema-associated-file` | `doc/md/ISO-16684-1-2012.md` stops after section 7.2; ISO 16684-2 is not held |
| `signatures/pades-profile`, `…-pades-t-profile`, `signature-object-conforms-to-pkcs7`, `revocation-…-crls-member` | ISO 14533-3 and RFC 2315 not held (`doc/md/rfc` holds 3125 and 5280); Q2291 is the owner's |
| `conformance/no-deprecated-features` | `deprecated_in` has no resolver from a document's dictionary, and a feature is not a key |
| the embedding licence, both `metadata/identification-amendment-…`, `colour-is-specified-device-independently`, both `jpeg2000-device-colour-…`, `appearance-graphics-conform`, `tagged-pdf`, `word-boundaries`, `removed-scripts-kept-as-xfdf` | structural: a licence, a fact the file does not state (ADR 6534), a delegation to the rows that judge it, a clause family, a language condition, a processor's duty |

- Ledger: §9.6.5.1 and §9.6.5.2 `implemented`, not edited. No owner audit file edited. `how-a-glyph-reaches-the-screen.md`'s
  Stage 1, Stage 2 and whole walk re-read: they describe the code table and drawing, unchanged; stamped, not corrected.

**Gates.** `final.sh`: the template's stages over round 2802's `-p` set (pdf-font, pdf-archive, the converter, pdf-model
and seven callers; no fuzz stage), then pdf-model's three gates and both archive corpora behind the lock. Stamps equal;
fmt, clippy, bins, the Windows lint, nextest, rustdoc, corpus, raster_golden, drawn_while_read, the validator corpus and
`archive_corpus` 0; nextest 8046 of 8046, failed 0 and expected 0 against `expected-failures-current.json`; raster_golden
held 974, moved 0; `archive_corpus` 8 of 8. Conformance 100, 538 of 540: this record's placeholder and its 43 lines.
Both were rewritten after the run, and conformance was rerun alone on the final record: 540 of 540.

**Left, in order.** (1) Section 6.2.11.5's reading of the fill: `program_glyph` leaves it unanswered, so the width
row compares nothing where `.notdef` is drawn. (2) A bare CFF's unencoded code has neither glyph nor name, and
deciding it needs Technical Note #5176, which is not held. (3) The owner's answer to Q2291. (4) When part 4's
dated revision is published, `embedded-files/associated-file-media-type`'s population.
