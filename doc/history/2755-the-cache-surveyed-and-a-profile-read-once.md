# 2755 — The two caches surveyed, and an `ICCBased` profile read once per stream

2026-12-10, `pdf-viewer-lane7`, `round-2755` on main `c4fd2a410`; ADR 6245.

- **The survey**: `safedocs survey` over `corpus-cache/safedocs` and `corpus-cache/tika-issue-tracker`
  in shards of 100 symlinks, each shard one process under a wall clock and a 1.9 GiB data limit, six
  shards at once under one `--long` hold; a shard that did not exit 0 was re-run one document per
  process, so a panic, an abort or a hang is pinned on its file. The census and its witnesses are
  outside the tree; `safedocs survey` is the command that counts.
- **`safedocs survey` now says "drew nothing"** for a first page that reached the rasteriser, drew
  without error and composited no pixel, with the display list's command count, so a blank page is a
  class of its own beside the refusals (`Verdict::drew_nothing`).
- **No panic.** Every abort was an allocation refused at the data limit, in three shapes: a page
  that holds many large images at once (completes at 2.1–2.5 GiB unbounded), one image mask at 450 MB,
  and `render_cpu::scan::aliased::flatten` asking for 1.6–3.2 GB of edges for one stroke on a page
  past the measured limit (three documents, one also a hang). That last is a defect — `MOST_CHORDS`
  bounds one curve and nothing bounds a path — and its site is `crates/render-cpu/src/scan/`, which
  another round held this session; it is handed over with its witnesses, not fixed here.
- **One hang fixed** (ADR 6245): `GHOSTSCRIPT-696439-0.pdf` drew 1 905 images each naming one 2.6 MB
  CMYK profile through an inline array, and every draw inflated and parsed it twice — past 120 s,
  where poppler takes 6. The profile is now kept per stream object on the document
  (`Document::derived`), both answers and the bound reached, under 64 MiB. The test failed first.
- **The largest refusal classes agree with poppler and mupdf**: every "no first page" witness and
  every sampled "drew nothing" fails or draws blank in both; "not a PDF" is HTML and JSON fetched as
  PDF. The largest `incomplete` classes are named reports on malformed fonts that still draw (no
  `/FontDescriptor`; a glyph the program describes empty), each already argued in its ADR.
- **Ledger**: §8.6.5.5 stays `implemented`; its row now lists `profiles.rs` and the new test.
- **Owner audit files not edited.**

**Gates.** `final.sh` (`-p pdf-colour -p safedocs -p conformance`, with the audit difference, the corpus and
golden walks and `fuzz` added), one run: fmt 0, clippy 0, bins 0, rustdoc 0, corpus 0 (71 incomplete,
ceiling 71), golden 0, fuzz 0. Nextest 100 (778 of 780) and conformance 100 (534 of 535): this record's
Gates paragraph, written after the run, and in nextest also the teaching stamp on Stage 3 of
`how-a-page-lands-on-the-screen.md`, which rests on `pdf-colour/src/colour/`. The stage was re-read
whole and still holds — a memo changes what a parse costs, and a hit still reports a profile a bound
stopped — and was stamped mid-run, so the run's two stamps differ by `stamps.tsv`. Audit difference
2 new against 0 expected, those two. `records` and `teaching` were rerun alone after.

**Left**, in order: the aliased flatten's unbounded edges; nine hangs (compositing, image decoding);
single allocations of 0.5–1 GiB not yet read; the many-images memory high-water.
