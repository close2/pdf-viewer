# 2798 — A /UseCMap stream judged by the CMap it names, and a Type 3 encoding read through its base everywhere

2026-12-11, `pdf-viewer-lane5`, `round-2798`, the validator lane. Round 2794's two left items; ADRs 6589 and
6590; no question filed.

- **A `/UseCMap` stream is the `CMap` its name identifies** (ADR 6589). The TWG's `A025-pdfa2-pass-a` builds its
  `CMap` on a stream named `KSCms-UHC-H`, which Table 116 predefines, and `pdf_font::stated::use_cmap` read every
  stream as another embedded `CMap`. Table 118 lets the entry be "a stream containing a CMap", §9.7.5.4 a) (quoted
  on `use_cmap`) makes it identify the `CMap` the program's `usecmap` indicates, and `/CMapName` names it. **Ours
  was wrong.** `a_use_cmap_stream_is_the_cmap_its_name_identifies` failed before. The brief's §9.7.5.3 a) is
  printed under §9.7.5.4 in both editions' `doc/md/`, as the tree cites it. ISO 14289-1 section 7.21.3.3 moves too.
- **One reading of a Type 3 font's encoding** (ADR 6590). `pdf_font::shown::type3_encoding` reads `/Differences`
  over a permitted base, as ADR 6560 made `pdf_archive::type3_encoding` do, and `pdf-archive` re-exports it, so
  the converter keeps its path; `a_type3_code_its_base_encoding_names_is_read_through_the_base` failed before.
  Its readers cannot move: no base names `.notdef`, and every name the three permitted bases give a code is
  listed (`every_name_a_permitted_base_gives_a_code_is_in_either_list`, which names a planted unlisted name).
- **The census**, `--stage claims` then `report` over a copy of round 2794's work, whose veraPDF verdicts this
  cannot move: `A025-pdfa2-pass-a` goes from fails to conforms at 2b, the one verdict of the corpora that moves,
  and `A025-pdfa2-fail-a` still fails on the row alone, as veraPDF does; both disagreement columns are empty for
  parts 2 and 4. The other rows that differ are the plant's path and the base's own amendment-form rows.
- No converter answer is owed: the converter refuses the row by name where it still fails and writes `/UseCMap`
  only as a name. `editions::SHIFTS` keeps §9.6.5.3, cited at the re-export (`editions` 0, 7 of 7). Ledger: 9.6.5.3
  and 9.7.5.4 gain code and test pointers, `implemented` before and after; no owner audit file edited; no stamped
  teaching stage names a touched file.

**Gates.** `final.sh`: the template's stages over `pdf-font`, `pdf-archive`, `pdf-archive-convert`, `pdf-model`
and the seven crates that call the validators or the converter (no other reverse dependency calls a changed
function, and no public type changed, so no fuzz stage), then `pdf-model`'s three gates and both archive corpora
behind the lock. Stamps equal; every stage 0: fmt, clippy, bins, the Windows lint, nextest, rustdoc, conformance,
corpus, raster_golden, drawn_while_read, the validator corpus and `archive_corpus`. Nextest 8037 of 8037, failed
0 and expected 0 against `expected-failures-current.json`; conformance 540 of 540; raster_golden held 974, moved
0; the validator corpus missed 0 and over 0 at every target; `archive_corpus` 8 of 8. The census line and this
paragraph were written after the run, and conformance was rerun alone on them: 540 of 540.

**Left, in order.** (1) `unlisted_glyph_name`'s Type 3 branch does not pass `.notdef` over, though its comment and
`references_an_unlisted_glyph_name`'s say it does, so a shown code `/Differences` names `.notdef` rules section
6.2.11.7.2's second exemption out: whether such a glyph counts among the glyphs referenced is a reading for the
clause first. (2) The owner's answer to Q2291. (3) Parts 1 and 3 are claimed and not judged.
