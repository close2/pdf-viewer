# 2747 — The whole read held whole

2026-12-10, `pdf-viewer-lane5` on branch `round-2747` (653d95352, `main` after round 2741).
ADR 6181; 6182 to 6188 unused; Q2248 unused.

**The whole read is held by a test (ADR 6181 §1).** `pdf-archive`'s `whole_read` runs the whole
read alone on a fresh document, keeps the log, then judges every row of every target one at a
time through the report's own `judge`, and names any row after which the log holds a repair, a
cut or a count the whole read had not logged, with its target and classes. Shown failing on a
planted row that decodes `/Info`'s `/Title` (named with `syntax/text-string-undecodable`);
passing on the fixtures, every PDF under `crates/*/tests`, one file in sixteen of both corpora
(an ignored test and a gate stage), and once the whole of both: 4 385 files, nothing past it.

**The survey's walk read (ADR 6181 §2).** Over ADR 6085's thirty at part 4, in a report's order,
pinned to one core: the survey is 27.78 G instructions. Lexing is about a third, the windowed
decode an eighth — both `pdf_model`'s reader, duplicated by the hexadecimal walk, the exemption's
names and the whole read's decode; the walk's own dispatch a fifth, `note_shown` a tenth. Nothing
`pdf-archive` alone can share: a form walked again per page is 224 of 6 474 opened streams, and a
memo of the exemption's names by stream was exact and cost +0.07 % instructions (each stream is
read once there), so neither was taken. Cycles under the shared machine's load varied by half
between identical runs and decide nothing here.

**A crasher (ADR 6181 §3).** `reach`'s `read_names` and `holds_a_stream` followed arrays into
arrays unbounded: `/Contents 4 0 R` with `4 0 obj [4 0 R]` aborted the validator on a stack
overflow (`tests/reach.rs`, aborted before, passes after). An array's items are now read as
streams (§7.7.3.3). Every report of the 4 385 files at six targets is byte-for-byte the same;
a part-4 report over the thirty went from 94.30 G to 94.22 G instructions.

**Gates.** `final.sh` (`-p pdf-archive -p pdf-archive-convert`, with the Windows lint, the
`pdf-archive` corpus, `archive_corpus` and the `whole_read` sample) exited fmt 0, clippy 0, bins 0,
nextest 0 (1623 passed), doc 0, windows 0, corpus 0, archive_corpus 0 (8 passed), whole_read 0
(1 passed), and conformance 100 on this paragraph unwritten; written, the conformance stage was
run again alone. No test fails, as `expected-failures-current.json` expects.

**Left, in order.** (1) ADR 6142's reader, now with three consumers (the hexadecimal walk, the
exemption's names, the whole read's decode): a normal lane owning `pdf_model`'s reader.
(2) `note_shown`'s per-string map is the survey's dearest own work. (3) Round 2735's handed-on
`pdf-syntax`/`pdf-model` items.
