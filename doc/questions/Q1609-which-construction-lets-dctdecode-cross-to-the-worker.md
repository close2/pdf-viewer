# Q1609 — Which construction lets `DCTDecode` cross to the confined worker without slowing the turn?

Asked by round 2461, which took the owner's `A1129` option 2 ("move DCTDecode (zune-jpeg) into
pdf-sandbox's confined worker"). This blocks nothing. Until it is answered, `zune-jpeg` lives in
`pdf-sandbox` beside the other codecs, its worker answers a `DCTDecode` request, and `pdf-model`
still decodes every JPEG in its own process through `pdf_sandbox::jpeg::decode_in_place` (ADR 4283).

## What was built

`zune-jpeg` and the code around it (Table 13's ranking, the `DNL`, the bands at restart intervals and
at rows) moved from `pdf-model` into `pdf-sandbox`. `Request::Jpeg` carries the codestream, Table 13's
stated `/ColorTransform` and whether a raster or a soft mask's luminance is wanted. A frame the
ordinary worker's ceiling cannot hold goes to a worker sized for it. `pdf-sandbox`'s
`tests/jpeg_decode.rs` holds that the worker answers what the same decode in place answers.

## What the worker's route cost

An A/B in one clock hold. A is main and B is this round with every `DCTDecode` sent to the worker.
The machine was loaded to between 16 and 49.

- **Launch, four runs, A B B A.** Two counted figures leave their bands. The first frame's own
  instructions fall by the decode that left the process: 41289 to 35772 thousand on
  `Well-Tagged-PDF-WTPDF-1.0.pdf`, and 63781 to 46435 thousand on `bug1815476.pdf`. The first page's
  clock, in milliseconds, A then B: WTPDF 110.8 and 123.5 against 101.4 and 108.9; bug1815476 126.8 and
  104.1 against 109.4 and 288.6. Page one is not measurably slower at this load. WTPDF's page one now
  starts a worker that it did not start before.
- **Turn, one run each.** `issue12841_reduced.pdf` page 1 is a 5280 × 3792 photograph with restart
  intervals. Its turn took 100.92 ms on A and 450.83 ms on B, against a band of 78.10 to 152.40. In
  the worker, the frame is decoded whole: the decoder worker's system-call filter admits no thread,
  so the bands that put this frame on several cores cannot run there (ADRs 1433, 1513). The
  80-megabyte raster then crosses the pipe and is copied once more on arrival. The other rows are in
  `doc/adr/4283`.

A regression fails the gate, so `pdf-model` does not take the worker's route.

## Constructions that could pay nothing

1. **Threads in the decoder worker.** Admit `clone` with `CLONE_THREAD` alone, plus `rseq` and
   `set_robust_list`, as the interpreter worker's profile does (ADR 4060). Size a `rayon` pool from a
   count the parent passes at start: `available_parallelism` reads cgroup files the filter refuses.
   This puts the bands back. Cost: the decoder worker's filter widens by the interpreter's thread
   rule.
2. **The raster in shared memory.** The worker writes into a `memfd` the parent maps, instead of
   sending 80 MB through a pipe and copying it twice. Cost: a descriptor-passing step in the
   protocol, which the media worker's ring already does (ADR 3514).
3. **Several workers.** A page's images, or a frame's bands, go to a small pool of decoder workers.
   Cost: N processes and their memory ceilings, and a pool size that has to be measured.

## Recommendation

**Build 1 and 2 together, then measure the turn again.** Either one alone is unlikely to be enough
for a 20-megapixel frame. Without bands, the whole-frame decode is 69 ms on this row (ADR 1513).
Without shared memory, 80 MB through a pipe and two copies add tens of milliseconds more. If both
together bring `issue12841_reduced.pdf` and `22060_A1_01_Plans.pdf` back inside their bands,
`pdf-model`'s one call changes from `decode_in_place` to `pdf_sandbox::decode`. The `zune-jpeg` row
in `doc/stack.md` then moves to the confined group, and `unsafe_dependencies.rs` holds it there. The
alternative is to keep option 1's accounting for `zune-jpeg`, as ADR 4259 did for `zlib-rs`. That is
what the tree does meanwhile.
