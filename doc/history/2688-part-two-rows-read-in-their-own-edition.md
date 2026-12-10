# 2688 — PDF/A-2's rows read in the edition part 2 names, and the walks' quotations gated

2026-12-10, `pdf-viewer-lane5` on branch `round-2688` (e5adab836, `main`). The PDF/A validator lane.

- **The instrument** (ADR 5709): `python3 tools/pdfa-editions.py` lists the implemented part 2 rows
  whose cited ISO 32000-2 clauses state a requirement ISO 32000-1:2008's counterpart does not, or
  the reverse, and the rows whose predicate cites no clause, by veraPDF part 2 corpus reach;
  `--count` prints both, `--row` the sentences. `editions::READ_IN_BOTH` (fourteen rows whose
  comments already read ISO 32000-1:2008, and the eight below) is subtracted, each entry held by a
  test to an implemented part 2 row. `Part::Two`'s comment names the command.
- **Premise held**: most high-reach rows were already edition-aware (blend modes, annotation
  subtypes, widths). **Rewritten**: `logical-structure/catalog-language-identifier` and
  `element-and-property-list-language-identifiers` — ISO 19005-2 section 6.7.4 names ISO
  32000-1:2008, 14.9.2, whose identifier is an RFC 3066 tag; §14.9.2.2 narrowed it to BCP 47, so
  `en-a` and `de-DE-DE` failed a conforming PDF/A-2a file. `pdf_model::structure::rfc_3066_language_tag`
  is PDF/UA-1's private grammar made the one public function both use (ADR 4609). Test
  `a_part_two_language_is_an_rfc_3066_tag_which_bcp_47_does_not_narrow` failed on the unfixed
  predicates (`"en-a"`: 1 finding, expected 0). The corpus' four 6-7-4 failures (`12-BE`, `de/AT`,
  `-BG`, a Cyrillic subtag) are RFC 3066 failures too. Count after: `--count` differ 73, uncited 53.
- **Read, no verdict moved**: the six page-tree rows — ISO 32000-1:2008's Table 29 states what they
  judge; what §7.7.3.2 adds (the writer's `/Count`, no node referenced twice) none judges.
- **Walk gates** (review 2321): **W58** — `teaching.rs` holds each walk's `§` to a clause ISO
  32000-2 has and each blockquote to that standard's text in the clause cited last before it; it
  found one (the glyph walk quoted Table 109's `/Widths` after citing §9.8.3.3; the lead-in now
  names §9.6.2.1). **W59** — every `Type::member` pair whose type the tree defines names a member
  its definition or an `impl` file states; an undefined type is a fault unless `FOREIGN_TYPES`
  lists it (`QGuiApplication`). The calibration plants eight faults and sees eight. **W57**
  argued: its premise holds, but a per-walk hash stamp taken before G3–G8's re-reads would
  certify the drift review 2321 measured, so it follows them, with the owner's word on the duty.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-model -p conformance` (plus fuzz check, a public
function added; the `pdf-archive` corpus tests are in its nextest): first run fmt 1, clippy 101
(`expect_used` in two `teaching.rs` helpers), bins 0, nextest 100 (4400 of 4402; the two were this
record's length and Gates paragraph), doc 0, conformance 100 (the same two), fuzz 0. Second run:
fmt 0, clippy 0, bins 0, nextest 0 (4402 passed, 27 skipped; `audit-diff.py` failed 0, expected
0), doc 0, conformance 0, fuzz 0, stamp equal at both ends; conformance 0 again after this line.

**Left, in order.** (1) The sieve's rows, highest reach first. (2) `pdf-transform`'s archive
`languages.rs` keeps only BCP 47 tags for part 2, where RFC 3066 admits more (lane 4). (3) W57.
