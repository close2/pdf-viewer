# 2613 — A `cmap` read in order, and a copy that steals nothing

2026-12-08, worktree `pdf-viewer-lane3` on `main` at `bb83d0d62`. The batch's robustness round
(`CLAUDE.md`'s second denominator); ADRs 5109 and 5110.

- **The oracle, before**: 1981 pages; 1039 agree, 47 contradicted, 834 ambiguous, 3 our geometry,
  1 reference geometry, 49 not comparable, 8 no render — every page held by name, none as a
  departure of ours. `undrawn`'s head is ADR 0433's Identity-H class (13 files, the file's).
- **So the census went to a population no round had walked**: `batch5`'s fourteen small trackers
  (366 documents, 19 incomplete) and `batch4`'s `LIBRE_OFFICE` and `OOO` (7131).
- **Cause 1, silent wrong glyphs (ADR 5109)**: `androidpdfviewer-12-0.pdf` drew `Rea` for
  `Really`. Its eleven `TrueType` subsets list format 4 `cmap` segments out of `endCode` order and
  `read-fonts` binary-searches them. `sfnt::repaired_cmap_order` puts disjoint segments in order,
  moving each `idRangeOffset` by two bytes a place; class `font/sfnt-cmap-order`, mapped in
  `pdf-archive`. `examples/cmap_segment_order_census` over pdf.js, the submodules and the
  issue-tracker cache: 23 programs in 3 of 33 833 documents (this one, `MOZILLA-843220-0.pdf` of
  the same producer, `PDFBOX-4931-0.pdf`); all three now match `pdftoppm`. Ledger §9.6.3
  `implemented` before and after, two tests added.
- **Cause 2, a page that never finishes (ADR 5110)**: the `batch4` survey hung with all four rayon
  threads in `Sandbox::take`. A thread holding a worker copied the region out on rayon's pool,
  stole another image's decode while it waited, and that decode waited for a worker. The copy now
  runs on scoped threads. The survey completes: 7131 documents in 135.6 s, 159 incomplete.
- **Not ours, read and left**: `prawn-972-*` and `pdfkit-814-0` embed odd-length glyphs under a
  short `loca`, and FreeType refuses the same glyphs; `parsr-194-*` and `/F12` were not opened.
- **Tests that failed first**: `a_cmap_whose_segments_are_out_of_order_is_read_in_order` (repair
  off: fails); `the_copy_out_of_a_region_runs_no_job_of_the_pool` (rayon copy: three of three).
- **Looked at**: the witness at 2× beside `pdftoppm`, whole page; the two now match.
- **Golden pages expected to move**: none; the census finds no such program in the tracked corpus.
- **The oracle, after**: the same seven counts to the page; the gate passes.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-font, pdf-archive, pdf-sandbox 0 at
the third run (an `Option<Option<_>>`, fixture arithmetic); `pdf-sandbox --bins` 0; nextest
`--lib --bins --tests -j 8` under `xvfb-run -a` of pdf-font, pdf-archive, pdf-sandbox, pdf-model,
pdf-transform: 6099 of 6099, audit difference 0 against 0; rustdoc 0; conformance 0.

**Left**: `batch4/pdf.js` (2368) unsurveyed; `batch4`'s 159 incomplete, led by 34 `/Font` names
no resource defines and 16 fonts whose codes reach no glyph; the `loca` written with floored
odd offsets (`prawn`, `pdfkit`) has no derivation yet; `examples/cmap_segment_order_census` over
the SafeDocs crawl.
