# 2717 — The converter answers the rows the validator added, and a CID-keyed CFF begins with ROS

Lane 4, the PDF/A converter, in two parts with a handover.

**ROS (ADR 5943): no writer bug.** The CID-keyed rewrite (ADR 3446) writes `ROS` as the Top DICT's
first operator, as Adobe TN 5176 section 18 requires. veraPDF 1.30.3 warns "does not begin with ROS
operator" when its one-operand offset guess misses and its full parse then finds ROS; called on our
program it warns and still reads a CIDFont, and Adobe-style operands miss the guess too. A pin,
`cid_keyed_by_map.rs`'s parse of the written Top DICT, asserts ROS first.

**The validator's rows (round 2706's ADRs 5853–5858, read and not edited).**
- 5853 → ADR 5941: an extension container stated as an `rdf:Seq` is renamed an `rdf:Bag` before
  the cut (`pdf_model::xmp::seq_as_bag`); an `rdf:Alt` is not. Failed first; ours and veraPDF pass.
- 5854 → ADR 5942: an unlisted property joins its namespace's existing description
  (`pdf_model::xmp::describe_properties`), a new description only where none exists, a named refusal
  where one exists and cannot be extended. Failed first; ours and veraPDF pass.
- 5855 → ADR 5944: `fonts/to-unicode-maps-every-shown-code` is answered by the existing derivation
  (producer's usable values kept, a missing code derived through the AGL algorithm, the font refused
  by name where one derives nothing), and struck from `archive_unconsidered.txt`. Two tests on a
  Type 1 fixture whose Foxit Serif program has its `Euro` string respelled `A.sc` or `g471`; both
  failed first on the catch-all; the remedy's output passes ours and veraPDF at 2u.
- 5856: nothing to code; round 2710 found the Type 3 width remedy already meets part 2.
- 5858 → ADR 5945: the row stays the content-stream fence's refusal (`ACTUAL_TEXT_IS_ON_THE_PAGE`);
  a pin test, no output to judge.
- 5857 → ADR 5946 and **Q2218**: a PDF 2.0-only type is mapped at part 2 only as the producer or the
  operator stated; Annex M and ISO/TS 32005 state no mapping, so a default is the owner's question.
  A pin test of the refusal on `Artifact`.
**Stale comments.** Seven lines in `pdf-syntax`, `pdf-model` (three files) and `viewer-core` named
`pdf-transform`'s archive; they name `pdf-archive-convert`, and `viewer-core`'s two no longer say
the converter depends on it (neither crate does). `pdf-archive`'s `table/fonts.rs` is lane 5's.
**Ledger.** The ISO 32000 clauses cited (9.10.2, 14.8.4, 14.9.4) were and stay `implemented`.

**Gates.** One run over `-p pdf-archive-convert -p pdf-model -p pdf-syntax -p viewer-core`: fmt 0,
clippy 0, the Windows lint 0, worker bins 0, nextest 0 (5929 passed, 51 skipped; no failure, so
nothing against `expected-failures-current.json`), `archive_corpus -- --ignored` 0, rustdoc 0, fuzz
0 (`pdf-model`'s public API grew); conformance 0 after this paragraph was given its statuses.

**Left, in order.** (1) Q2218's answer. (2) A Type 3 font is outside the ToUnicode row (the
validator asks `LoadedFont`), which lane 5 may want to read. (3) `pdf-archive`'s `table/fonts.rs`
stale comment, lane 5's file.
