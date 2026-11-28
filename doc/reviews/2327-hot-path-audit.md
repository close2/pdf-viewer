# 2327 — The page-turn path audited against principle 2

Round 2327, read-only, on main at `827062795`. It built nothing and ran no `cargo` command (the
brief's section 1). The findings, with file and line, the rule, the evidence and the first
measurement a fix round takes, are in [`2327-hot-path-audit/findings.json`](2327-hot-path-audit/findings.json).
The schema is 2309's.

## What was audited

The path a page turn takes, from interpretation to present, checked for work that is wasted or
not measured:
`viewer-core`'s arrangement and read-ahead, `pdf-model`'s interpreter and its per-interpretation
memos, `pdf-colour`'s space and function parsing, `render-raster`'s resource caches and its
present, `raster-gpu`'s pipeline store, frame submission and per-frame device objects, and
`render-cpu`'s groups, strokes and pixel passes.

The rules are principle 2 (latency first, nothing waits for warmth, page-turn latency is a gated
figure) and the rule under "On the tension between 2 and 4": an optimisation is justified by a
benchmark and explained by a comment.

Four mechanical censuses were run by subagents: device-object creation by caller chain, hot-loop
allocation, per-page recomputation in the interpreter, and parallel sites. Every site this review
files was re-read here at the cited lines. A site was dropped where the census found it but the
code or an ADR already answers it.

## What holds

- **The caches that exist are bounded and argued.** The FontCache is per document with a 2 MiB
  budget and a measured −31%. Glyph outlines live inside the kept font. The device's resource caches
  have a pin-based exit and a half-budget eviction (ADR 0297). The glyph atlas is keyed by what
  repeats, with counters that report what was asked for rather than a hit rate. render-cpu's mask
  and reduced-image caches have byte budgets. The census found no unbounded cache that is never hit.
- **The per-pixel CPU work is not where allocation hides.** `area.rs`, `scan.rs`, `blend.rs` and
  `shading.rs` allocate nothing per row or per pixel.
- **Per-frame threads are counted and argued.** raster-gpu starts its fan-out threads each frame
  on purpose (`encode/parallel.rs`'s module comment, ADR 1686), and `threads::count` makes that
  cost visible. No thread pool is built per call outside tests.
- **The interpretation within one page is well measured**: image decodes ahead (ADR 1321), the
  in-page raster and mask caches (issue16263), the ICC memo (3129278.pdf), function parsing once
  an interpretation (ADR 1644), and the parent tree left unresolved (96 M instructions).

## What does not hold

Twelve findings: three high, four medium and five low.

**Across pages, nothing is kept but fonts** (H01, H02, H03, H09). Every memo the interpreter has is
created empty in `Interpreter::for_page`: decoded images, soft masks, ICC spaces, shadings and their
functions. The output intent's profile has no memo at all. So a page turn repeats, for each page,
the work the in-page caches were measured to save within one page:
- an image several pages share is decoded and uploaded again, because the device cache is keyed by
  the samples' `Arc`;
- every PDF/A or PDF/X page parses its destination profile again.

No gate can see this. `turn_path` turns onto a fresh document's page, and the launch gate's
page-turn phase turns forward through pages that share nothing it counts.

**A turn back is a first turn** (H04). An off-screen page's display list is dropped at once, and no
page is read ahead except page one at launch. Whether the viewer may interpret the next page in
idle time is a question about deliberate speculative work, so it is put to the owner as Q1203.

**The device waits where principle 2 says nothing waits for warmth** (H05, H06).
- PipelineStore compiles under its one lock, and the warm thread compiles through it. A frame, or a
  present on the event thread, that needs only an already-built pipeline or a bind-group layout
  therefore waits for an unrelated compile. The design note chose the lock to stop a double compile
  and did not consider this case.
- A compute-lane frame reads its overflow word inside `submit`, which takes away ADR 1595's
  submit/collect overlap on the lane a moved view is drawn on.

**Unpriced rather than shown slow** (H07, H10, H11): per-frame buffers and bind groups, the folding
stroker's allocations, and six parallel sites without a floor or a figure. Each first measurement is
a counter or a pair of timings, and a fix follows only where the figure shows a share.

**One real allocation hazard on the CPU lane** (H08): the non-isolated knockout group makes three
surface-sized pixmaps for each element.

**One clarity nit** (H12): a reason written twice.

## Fix groups, in order

1. **G1-cross-page-caches** (H01, H02, H03, H09). A per-document memo for decoded rasters, ICC
   profiles and parsed functions, keyed as the in-page caches are, with the document in the key by
   lifetime, and one byte budget. Its first deliverable is a turn_path row inside a document whose
   pages share an image and an output intent.
2. **G3-device** (H05, H06, H07). Compile outside the store lock. Read the overflow word at collect.
   Then the counters.
3. **G2-turn-latency** (H04). A turn-back sample in the launch gate. Read-ahead waits for Q1203.
4. **G4-cpu-lane** (H08, H10).
5. **G5-figures** (H11, H12).

## What was read and what was not

Read:
- the every-round reading;
- principle 2 and the tension rule;
- `doc/performance.md` section 3e;
- `doc/checks/turn-path.toml`'s header and rows;
- the four crates' module documentation;
- reviews 2309, 2312 (A14) and 2317, to avoid re-filing.

Not read:
- `doc/performance.md` after section 3e;
- the launch-path bands;
- `render-gpu`, which is the cross-backend comparison and not on the turn path;
- the window hosts' own present loops beyond `quorra`'s turn dispatch;
- raster-gpu's encode fan-out internals (`encode/parallel.rs`, `lines_ahead.rs`), whose thread
  starts are argued in ADR 1686.

The census tables are in the round's scratch directory and are not committed.
