# 2726 — The validator held to the files that exist

2026-12-10, `pdf-viewer-lane5` on branch `round-2726` (78590c49f, `main` after round 2723).
ADRs 6013 and 6014; 6015 to 6020 unused; Q2227 unused.

**The cost survey.** `corpus_cost --threads 4` over `doc/corpora` and `doc/pdf.js/test/pdfs`:
1477 files, 1450 held to all six targets, no panic. 27 have no report because the reader refuses
them, 24 of them encrypted; the example used to drop them silently and now names each with its
error. The dearest file, `bug1978317.pdf` (65 563 objects), cost 23 s over six targets with no
dominant stage: every graphics row that walks the dictionaries found their positions again, and
the halftone rows their named halftones too. Both are now found once per `Examination`
(ADR 6013), and `is_a_font` no longer builds a string per dictionary per row. At PDF/A-4 that
file fell from 9.98 G to 7.94 G instructions, and two govdocs and jhove files by about 15 %. A
test holds each answer to one allocation and failed first on a plant that rebuilt it. The rest of
the top thirty is linear in the file: the content survey, the first whole read of the document,
the first lexing of its spans, and the font rows over thousands of fonts.

**The 95 sentences.** Each was read against `doc/pdfa/`, and three moved (ADR 6014). Part 4
section 6.5.2's timestamp sentence binds a file that carries a timestamp. It is now an Unchecked
row, because the profile is ISO 14533-3's. The writer sentences of Annex A.1 and B.1 are a
`shall` on a program, and are now Processor rows. 92 stay. `every_sentence_names_a_row_cited_at_
its_own_clause` failed first on the missing row.

**Lane 4.** No verdict moves: the converter's census reads Unchecked and Processor rows as never a
refusal. `doc/pdfa-remedies.md` lists the three.

**Gates.** The fail-first runs exited 101, and after the fix 0. `final.sh` (`-p pdf-archive`,
with the Windows lint, the `pdf-archive` corpus and the converter's tests) exited fmt 0, clippy 0,
bins 0, nextest 0 (1134 passed), doc 0, conformance 0 (527 passed), windows 0, corpus 0,
convert 0 (466 passed) and archive_corpus 0 (8 passed), stamp unchanged across the run. No test
fails, as `expected-failures-current.json` expects. Only this paragraph changed since.

**Left, in order.** (1) `metadata/file-identifier-changes-with-history` reads each revision
through empty caches (351 ms on `bug1978317.pdf`), though a file of one revision has nothing to
compare. (2) One walk per graphics row is linear, and sharing it is a redesign. (3) Lane 4's
lines from ADR 5887, carried over.
