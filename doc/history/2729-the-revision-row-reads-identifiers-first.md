# 2729 — The revision row reads identifiers first, and the graphics walks priced

2026-12-10, `pdf-viewer-lane5` on branch `round-2729` (1a40a520c, `main` after round 2726).
ADRs 6037 and 6038; 6039 to 6044 unused; Q2230 unused.

**The revision row (ADR 6037).** Sections 6.6.5 and 6.7.4 were read again: one implication, an
`xmpMM:History` entry added *then* the changing identifier modified, between two revisions. Only
two revisions stating the same identifier can fail it. The row now walks the revisions once
reading no object, and reads histories only where two catalog-naming revisions could state the
same identifier — the comparison ADR 5581 built, unchanged. On `bug1978317.pdf` (one revision, the
catalog in an object stream) the report at PDF/A-4 fell from 7.94 G to 6.55 G instructions; the
thirty dearest files from 82.19 G to 80.96 G. A test counting the histories read failed first
(exit 101) on a plant that always ran the second walk.

**The graphics walks (ADR 6038).** Sixteen predicates each walk the population. A temporary probe
over the thirty dearest files: fifteen extra walks are 3.13 G of an 80.99 G report, 3.9 %, the
most a shared walk could save. Not built; the probe was removed.

**corpus_cost.** 1 477 files, 1 450 held to all six targets, 27 refused by the reader as before, no
panic. The revision row was the dearest stage of 173 files (3.7 s) and is now of 95 (0.09 s); it
left the population's thirty dearest stages (6.2 s before). `bug1978317.pdf`'s dearest stage is now
`graphics/no-transfer-function-in-a-graphics-state`.

**Gates.** The fail-first run exited 101, and after the fix 0. `final.sh` (`-p pdf-archive -p
pdf-archive-convert`, with the Windows lint, the `pdf-archive` corpus and `archive_corpus`) exited
fmt 0, clippy 0, bins 0, nextest 0 (1604 passed), doc 0, windows 0, corpus 0 (missed and over 0
at all six targets, read with `--nocapture`), archive_corpus 0 (8 passed), stamp unchanged across
the run; conformance 100 (530 of 531) on this paragraph's placeholder alone, and 0 for
`records` once written. No test fails, as `expected-failures-current.json` expects. Only this
paragraph changed since.

**Left, in order.** (1) The content survey, `file-structure/no-encryption` and the hexadecimal
lexing are the population's three largest stages, each linear in the file. (2) Lane 4's lines from
ADR 5887, carried over. (3) A kept-identifier file reads each revision's catalog through cold
caches; sharing unchanged reads is `pdf-syntax`'s `as_of` to offer.
