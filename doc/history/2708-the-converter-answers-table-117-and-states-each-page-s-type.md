# 2708 — The converter answers Table 117, and states each page's type

2026-12-10, `pdf-viewer-lane4` on branch `round-2708` (c49c43169, `main` after round 2703). The PDF/A
converter lane. Ledger: §7.7.3.3 and §9.7.4.2 stay `implemented`, gaining their code and test paths.

**Table 117 (ADR 5869).** Round 2702's row `fonts/cid-to-gid-map-only-on-embedded-type2` (ADR 5823)
landed from its patch, unchanged, with the converter's answer: `cid-to-gid-map-removed`, mechanical,
removing the map where every CID selects the same glyph without it — a `CIDFontType0`'s `Identity`, a
map stream ADR 3446's CID-keyed rewrite already states in the charset, a Type 2 `CIDFont` naming no
program (ISO 32000-2 §9.7.4.2 has the entry ignored) unless the substitution embeds TrueType in it;
anything else refused by name. The three tests ADR 5823 named were two shapes: `cid_keyed_by_map` and
`type1_under_cid_font` failed for want of a remedy, while `cut_program`'s source met the row and its
`as-shown` conversion broke it — the substitution writes a Type 1 face into a cut Type 2 `CIDFont`
(now a `CIDFontType0`) and `fonts/cid-to-gid-map-present`'s rewrite then wrote `/Identity` into it.
That rewrite now writes only into a `CIDFont` still Type 2 as written. The three tests are unchanged.

**The page `/Type` (ADR 5870).** §7.7.3.3's Table 31 makes `/Type` required and `Page` for a page,
§12.7.7 keeping `Template` out of the tree; ISO 19005 section 5.1 holds both parts to it. A new row,
`file-structure/page-object-states-type-page`, and its remedy `page-type-stated`. The test
`a_page_object_stating_no_type_page_is_given_it` (both shapes, both parts) had no decision to read
before. `T02-03_001_page-object-no-type` and `_002_page-object-wrong-type`: converted at 2b, 2u and 4,
all six outputs PASS in veraPDF 1.30.3 (4f is refused by name, as before).

**ADR 5725's step 5 was not started.** Items 1–2 took the round's first half; the move with its gates
did not fit the rest. Counted on this tree: 135 source files, 84 files under `tests/archive/`, 196 ledger
code paths on 95 rows, 20 documents. One question precedes the move: three test files mix the two
crates, and "split by test" does not separate `encrypted_sources.rs`'s four every-verb loops, whose
archive half has to become a test of its own in the new crate; `annexes_d_f_i_spec_audit.rs`, an audit
file, has one converter test of its two.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-transform -p quorra-transform`, with the Windows lint,
both corpus gates and fuzz added (`Rewrite` gained two variants). One run: fmt 0, clippy 0, windows 0,
bins 0, nextest 0 (2127 passed, 34 skipped; `audit-diff.py`: failed 0, expected 0, the manifest
unchanged), corpus 0, archive_corpus 0, doc 0, fuzz 0, conf 100 — two record checks reading this record
(the paragraph unwritten, and a path outside the tree here and in ADR 5869); both fixed, and conformance
run again with this paragraph written: 0 (524 passed). Stamps equal.

**Left, in order.** (1) ADR 5725's step 5, from the handover. (2) The Table 117 fixtures' outputs through
veraPDF (they are built in test code; the habit asks it of every fixture output).
