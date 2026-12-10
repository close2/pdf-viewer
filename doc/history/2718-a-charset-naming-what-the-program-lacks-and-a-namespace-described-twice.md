# 2718 — A CharSet naming what the program lacks, and a namespace described twice

2026-12-10, `pdf-viewer-lane5` on branch `round-2718` (8d9666acd, `main` after round 2710).

**`/CharSet` (ADR 5949, taking 5888).** ISO 19005-2 section 6.2.11.4.2's sentence asks completeness,
and its second note makes ISO 32000-1:2008 9.8's statements normative. Table 122 defines the entry as
the names defined in the subset, so a name the program lacks is a breach of the same row. This is the
step ADR 3265 took for Table 124's `/CIDSet`. Section 5.1, ADR 5856's route, gives the same answer.
ISO 14289-1 section 7.21.4.2 states the same sentence and note, and part 4 states neither.
`pdf_font::shown::charset_disagreement` returns both directions. The `pdf-archive` row and
`pdf_model::pdfua`'s `FontRule::CharSet` report either direction. Tests in both crates failed first.
`6-3-5-t02-pass-a` and `7.21.4.2-t01-fail-b` now fail the row at 2b. The corpus names are split, so
they are evidence and decide nothing. Lane 4 owes nothing: `DescriptorSetRemoved` answers both.

**One description per namespace (ADR 5950): silent.** Section 6.6.2.3, Tables 2 to 6 and ISO 16684-1's
held text were read. Nothing counts descriptions. Table 2's container is a Bag, and section 6.6.2.3.2
foresees a schema extended in a second stream. ISO 16684-1 never uses the word *schema*. ADR 5887's
record stands, and no row is added.

**`tools/archive-cross-check.py`** sets `sys.dont_write_bytecode` before loading `verapdf-census.py`.
`tools/__pycache__` was written before the change and is absent after it.

**The cross-check after**, over round 2710's 47 disagreeing sources at all six targets, against
8d9666acd. Main has since taken round 2715's merge; lane 4's round 2717 is not in it. There were 282
conversions and 134 outputs written. veraPDF found 93 outputs compliant (79 before) and failed 41 (47
before); none went unanswered (8 before). 13 veraPDF-only rules remain. 6.2.11.4.2-1 remains only on
`facct2025`, already ruled veraPDF's. Every one of the 13 is ruled in ADR 5859 or
`doc/pdfa-blocking-issues.md`.

**Gates.** `final.sh` covers `-p pdf-font -p pdf-archive -p pdf-model`. `pdf-model` is in the set
because its 7.21.4.2 check reads the helper. It also runs fuzz (a public item changed), the
`pdf-archive` corpus, `pdf-archive-convert`'s tests and `archive_corpus`. Exits: fmt 0, clippy 0,
bins 0, nextest 0 (4463 passed), doc 0, fuzz 0, corpus 0 (1 passed), convert 0 (1128 passed),
archive_corpus 0 (8 passed). Conformance failed 1, this record's Gates paragraph, which then had no
exits. It is the only edit since; the rerun of `records` is in the report.

**Left, in order.** (1) Lane 4's three lines from ADR 5887 (5853, 5854's merge, 5855). (2) The 13
ruled rules wait on veraPDF upstream.
