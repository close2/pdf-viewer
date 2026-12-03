# Q1727 — What does one `DCTDecode` frame pay to cross to the worker, and is it removed before the pool?

Asked by round 2494, which built the owner's `A1614`: row bands in the decoder worker, then the A/B.
This blocks nothing. Until it is answered, `pdf-model` decodes every JPEG in its own process through
`pdf_sandbox::jpeg::decode_in_place`, and `zune-jpeg`'s row in `doc/stack.md` stays in the document
process's group (ADR 4323).

## What was measured

The whole turn file was walked three times for each arm, alternated, under one clock hold (`tools/bounded.sh
--lock --clock`). A is main. B is this tree with `pdf-model` calling `pdf_sandbox::decode`, and with
the worker cutting every frame at its rows (ADR 4321). The readings are in ADR 4323. In short, both
named rows stay outside their bands. So do `issue13931.pdf` and `issue14415.pdf`:

- `22060_A1_01_Plans.pdf` draws eight frames of 2630 × 2480 with no restart interval: four RGB
  photographs, and four grey masks. Its B turn is about three and a half times A's.
- `issue12841_reduced.pdf` is one frame of 5280 × 3792 with restart intervals. Its B turn is about
  twice A's. The frame is cut into bands on the worker's pool, as it is in place.

## Why the pool A1614 names does not answer the second

`Q1609`'s construction 3, a few decoder workers, lets 22060's eight frames decode side by side
instead of queuing through one worker. `issue12841_reduced.pdf` is one frame, already in bands on
the worker's threads, so a pool changes nothing there. What it pays is the crossing itself:
the codestream written into the pipe, the raster written into a fresh region, page by page, and
copied out once in the parent. That is about 80 MB for this frame. None of those costs has been
measured apart from the others.

## Recommendation

1. **Measure the crossing apart from the decode first**: one frame of `issue12841_reduced.pdf`
   timed in place against the worker, outside the turn walk.
2. **Remove what it finds before the pool.** The candidates are a region kept by the worker
   across requests, so its pages are faulted once rather than on every frame, and the parent
   handing the mapped region to the image as its samples, without copying them out.
3. **Then build construction 3**, as A1614 says, if 22060 still misses, and run the A/B again.
   Until both rows fit, the in-place route stays, as principle 2 requires.
