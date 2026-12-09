# 2650 — A draw is bounded by the pixels it composites

2026-12-09, worktree `pdf-viewer-lane3`, branch `round-2650` on `round-2645` (`3df97f040`). The batch's
robustness round: `batch6/poppler-gitlab` before and after, the witness's budget. ADR 5405.

- **The witness, profiled first** (release `render_at`, 0.1): 27% `scan::mask_fill`, 19% `area::read_off`,
  10% the overlap check, most of the rest `tiny-skia`'s pipeline — all per pixel, 1.99 G in 67 s. The
  brief's premise (composited area is the cost) held.
- **The bound (ADR 5405)**: `render_cpu::composited` — one counter a draw, shared by its strips, nested
  soft masks and glimpse strips; `encode_command` charges each mark its clip's rows by its device reach's
  columns (a pixel of margin, cut to the clip's `admits`) before drawing it, `draw_group` each group its
  band across the surface before its buffer. Past `COMPOSITED_LIMIT = 2^36` the draw is refused by
  `CpuRasterError::CompositedArea { spent, limit }`; `CpuRasterizer::composited` reads the spend.
  `safedocs survey` prints a `refused:` line for it; `safedocs composited --dir … [--scale]` is the census.
- **Census** (35 first pages, each alone at 1:1): the witness 1.99 G at 0.1 and 7.96 G at 0.2 (×4.00, so
  ~199 G at 1:1); the heaviest other page `GHOSTSCRIPT-688696-0` 33.0 G in 308 s, then `zip-37` 22.2 G,
  `poppler-57-0` 5.7 G, `poppler-LINK-250-0` 2.7 G; 27 under 0.7 G. 2^36 is 2.08× over the heaviest, the
  witness 2.9× above it: one refusal in 35. Most slow pages spend under 0.5 G: another cost.
- **Tests**, four in `composited::tests`: sheet-wide strokes charged the sheet and small squares their box;
  the bound's two sides on one list (`with_composited_limit(spent)` draws, `spent − 1` is refused by name);
  one strip and four spend the same; the counter alone. Without `encode_command`'s charge three fail.
  The cost (ADR 5405): a spend, so the witness is refused only after ~50 min at its own rate.

**Survey** `batch6/poppler-gitlab`. Before (`0496fe3ab`, 461 without `poppler-57-0`): 1034.5 s; 5
unopenable, 8 locked, 0 encrypted beyond us, 7 pageless, 59 incomplete, 6 slow (`poppler-983-0` 968 s
and `poppler-LINK-250-0` 966 s under load; 2.8 s and 59.8 s alone); no missing-decoder note. After
(this tree, 462): 187.6 s; 5, 8, 0, 7, 60 incomplete (the one more is `poppler-57-0`, `MAX_TILE_COPIES`), 3 slow
(`poppler-57-0` 176 s, `poppler-478-0` 54 s, `poppler-LINK-250-0` 53 s), 0 refused, no missing-decoder
note; every other document's verdict is the before pass's.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over render-cpu and safedocs; `pdf-sandbox
--bins` 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of those two and eight reverse dependents
7054 of 7054, audit difference 0 against 0; rustdoc 0; `fuzz` `cargo check --bins` 0; conformance 101, its
one failure this record's draft gates paragraph, 0 when re-run on the finished record. The four
`composited` tests re-run after the plant was reversed: 4 of 4.

**Ledger**: no row moved (§C.1 is informative; the bound is a documented choice). **Left**: `poppler-57-0`'s
group buffers held to their own band and columns (ADR 5365's left half); a demand bound refusing the witness
before it draws; the slow pages' other costs (`MOZILLA-1025105-2` 124 s, `GHOSTSCRIPT-692627-0` 191 s at
under 0.4 G); `PDFBOX`'s residue head.
