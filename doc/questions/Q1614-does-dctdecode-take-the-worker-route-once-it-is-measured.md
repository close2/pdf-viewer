# Q1614 — Does `DCTDecode` take the worker's route once that route is measured inside the turn's bands?

Asked by round 2465, which built the owner's `A1609` (constructions 1 and 2 of `Q1609` together).
This blocks nothing. Until it is answered, `pdf-model` decodes every JPEG in its own process through
`pdf_sandbox::jpeg::decode_in_place`, and `zune-jpeg`'s row in `doc/stack.md` stays in the document
process's group (ADRs 4283, 4306).

## What was built

- **Threads in the decoder worker** (ADR 4303). `Profile::Decoder` admits `clone` only with
  `CLONE_THREAD`, answers `clone3` with `ENOSYS`, and admits `rseq`, `set_robust_list` and
  `sched_getaffinity`. The third was not in the answer: the standard library's
  `pthread_getattr_np` asks it of every new thread. The parent passes `--threads`, its own pool's
  size. The worker decodes in the bands the frame admits, as in place.
- **The raster through a sealed `memfd`** (ADR 4304). One region per request. The parent seals it
  against writes before mapping it, checks the stated length against the size it asked for, and
  copies it out once.
- **Audit 2466's B02 and B05.** Neither the decoder nor the interpreter maps memory executable
  (ADR 4305). The parent holds a `DCTDecode` answer to its request's kind, width and size.

## What was not measured, and why

Six alternated turn walks of A (main's export) and B (this tree with `pdf-model` calling
`pdf_sandbox::decode`) were built and queued under one clock hold. The JPEG rows were
`issue12841_reduced.pdf`, `22060_A1_01_Plans.pdf`, `issue13931.pdf`, `issue14415.pdf` and
`images.pdf`. The hold queued for over seventy minutes behind another lane's, and the round's wall
ran out first. Nothing is known yet about whether the route fits. So `pdf-model` was not switched,
and nothing was re-banded.

## One cost the construction does not remove

`22060_A1_01_Plans.pdf` draws four photographs and four `DCTDecode` masks, none with a restart
interval. In place they decode beside each other on the pool (ADRs 1321, 1505). Through the worker
they queue one at a time, because one worker serves every caller. Each is sent as "among others",
so it is cut at restart intervals only, and with none it is decoded whole. The worker's pool,
though, belongs to one request at a time. In the worker every frame is in fact decoded alone, and it
could also be cut at its rows.

## Recommendation

Run the prepared A/B: `~/scratch/agent/r2465/ab-turn.sh` (with `build-arm.sh` and `build-a.sh` beside it), over the binaries in
`~/scratch/agent/r2465/arm{A,B}`, rebuilt if the tree has moved. Before that, let the worker cut
every frame at rows as well as at restart intervals, for the reason above. If both named rows stay
inside their bands, switch `pdf-model`'s one call and move `zune-jpeg` to the confined group, as A1609
says. If `22060` still does not fit, the next construction is `Q1609`'s third, a few decoder workers.
