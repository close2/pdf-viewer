# 2741 — A report is the same whatever read first

2026-12-10, `pdf-viewer-lane5` on branch `round-2741` (defed46b5, `main` after round 2735).
ADR 6133; 6134 to 6140 unused; Q2242 unused.

**Two order dependences (ADR 6133).** The repair log kept the first 4 096 sites of a class, so the
sites a report named depended on which read came first: it now keeps the least in the file's order
(`pdf-syntax`'s `RepairLog`, cuts likewise). No file of either corpus reaches that bound, so it was
not what moved round 2735's report. What did: the whole read was not whole. The action rows decode
the outline's titles, and rows following a reference find an object a section declared and never
listed by its own header; a log-reading row saw those repairs only when such a row — of this
examination or an earlier target's on the same document — had run first. The whole read now
follows every reference past the listed population, decodes those objects' streams, and reads the
outline; `objects()` stays the table's population.

**Shown first.** `tests/log_order.rs`: two row orders, by forced log order and by targets examined
in turn forwards and backwards against each alone — all three fail before (exit 101) and pass
after, as does `RepairLog`'s own test in `pdf-syntax`.

**Every report compared.** A temporary probe (removed) over 4 385 files at all six targets, each
target on a fresh document, on one document in table order, and in reverse: 9 files differed by
order before, none after. Against before, 11 files' reports changed and ADR 6133 explains each:
five base-standard rows at the first target go from met to failed on undecodable outline titles;
four gain at earlier targets the header-found objects later targets already named; two
(`JA1-1996-PDF`, `JA3-1998-PDF`) gain objects no row had followed. No other report changed.

**Cost.** The thirty dearest at all six targets: 569.91 G → 574.29 G instructions (+0.77 %).
The content survey's own walk (item 3) was not reached.

**Gates.** `final.sh` (`-p pdf-syntax -p pdf-archive -p pdf-archive-convert`, with the Windows
lint, the `pdf-archive` corpus and `archive_corpus`) exited fmt 0, clippy 0, bins 0, nextest 0
(2152 passed), doc 0, conformance 0, windows 0, corpus 0 (missed and over 0 at all six targets),
archive_corpus 0 (8 passed); stamp unchanged across the run. No test fails, as
`expected-failures-current.json` expects. A first run failed doc (a private intra-doc link) and
conformance (this paragraph unwritten); both fixed and the whole script run again.

**Left, in order.** (1) The survey's walk: what is its own work and what a duplicate inside
`pdf-archive`. (2) The whole read's closure is kept by construction for the two reads found; a
row that comes to call a `pdf_model` reader that logs owes it a read there. (3) The handed-on
`pdf-syntax`/`pdf-model` items of round 2735.
