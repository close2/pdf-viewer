# 2735 — The hexadecimal walk takes the whole read's decodes

2026-12-10, `pdf-viewer-lane5` on branch `round-2735` (52b81155c, `main` after round 2729).
ADR 6085; 6086 to 6092 unused; Q2236 unused.

**The three stages (ADR 6085).** Over the thirty dearest files at PDF/A-4, by `perf stat` and a
`perf record` call graph of a temporary probe (removed): the content survey is 27.67 G
instructions, its own walk and lexing; the whole read charged to `file-structure/no-encryption`
is 14.22 G, four fifths of it `flate` over every stream, and that is the floor — reading the file
once; the hexadecimal walk was 12.84 G, two fifths of it decoding again the object and content
streams the whole read had just decoded, since the memo keeps no decode past its budget. The whole
read now keeps those decodes and the walk takes them: 8.75 G, the whole read 14.29 G, the run
60.83 G → 56.81 G. Highest resident set over the thirty unchanged (355.7 → 354.2 MB).

**Refused first.** Moving the walk into the whole read changed the base-standard row at the first
target on one file of 4 385: the bounded log keeps sites in arrival order, and the walk's lookups
had moved before that row's read. The construction kept hands over data only. All 4 385 files'
reports at all six targets are byte-for-byte the same before and after.

**Handed on** (`pdf-syntax`, `pdf-model`; ADR 6085 has the numbers): the content lexing done
twice, by `pdf_model`'s reader and by `pdf_syntax::Lexer` (about 7 % of samples);
`fixed_format_number` (about 4 % in each lexing pass); the survey's windowed decode beside the
whole one (about 2.5 %); the log's order dependence.

**corpus_cost.** 1 477 files, 1 450 held to all six targets, 27 refused by the reader as before, no
panic. The hexadecimal row was the dearest stage of 34 files and is now of 30.

**Gates.** A test counting the memo's misses failed first (exit 101, two decodes) on a plant that
kept nothing, and passes after.
`final.sh` (`-p pdf-archive -p pdf-archive-convert`, with the Windows lint, the `pdf-archive`
corpus and `archive_corpus`) exited fmt 0, clippy 0, bins 0, nextest 0 (1606 passed), doc 0,
conformance 0, windows 0, corpus 0 (missed and over 0 at all six targets, read with
`--nocapture`), archive_corpus 0; stamp unchanged across the run. No test fails, as
`expected-failures-current.json` expects. Only this paragraph changed since.

**Left, in order.** (1) The handed-on items, for a normal lane. (2) The content survey, the largest
stage, whose remaining cost is its own walk. (3) Lane 4's lines from ADR 5887, carried over.
