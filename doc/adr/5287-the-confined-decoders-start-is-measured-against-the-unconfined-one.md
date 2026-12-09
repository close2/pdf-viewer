# 5287 — The confined decoder's start is measured against the unconfined one

Session 2635. Status: **accepted and built** (`crates/pdf-sandbox/examples/worker_start.rs`). ADRs
5198, 5223, 5285; CLAUDE.md's second principle, time-to-first-page.

## Context

The decoder's worker is not on the launch path unless page one holds an image it decodes — a
`DCTDecode` frame, which is common, or a JBIG2, JPEG 2000 or CCITT stream. Where it is, its start is
part of time-to-first-page, and ADR 5285 put four layers in front of it: a restricted token made,
the container's profile found or made, a job object made and the process put in it suspended, and
the read-backs in the worker. A layer that cost a page's first image tens of milliseconds would be a
regression of a gated number, and nothing measured it.

## Decision

`examples/worker_start.rs` starts `pdf-sandbox-worker` with nothing on its standard input and waits
for its end — created, confined, greeted and gone — by `lockdown::run_as_a_worker`, the decoder's
own start, and as an ordinary process, interleaved, the first of each printed apart as the cold
start. On the two-core Windows 11 notebook, release build, runs of 41 — the first two with the
standard library's pipes, the third with `CreatePipe`'s (ADR 5289):

| | cold | warm median | least |
|---|---|---|---|
| confined | 21.4, 20.7, 20.6 ms | 12.96, 12.96, 14.81 ms | 11.84, 11.62, 13.88 ms |
| unconfined | 14.0, 12.6, 16.3 ms | 10.81, 10.71, 12.19 ms | 9.83, 9.97, 11.09 ms |

So the layers cost about 2.2 to 2.6 ms a start warm, and 4 to 8 ms more cold, the first start of a
run, which finds the container's profile, against the 21 ms the print worker's start measured over its in-process job
(ADR 5198), where the profile was found rather than made. That is accepted without a band of its
own: the decoder's pool starts its workers, up to eight, only as a page's frames ask for them, after the document is
open, and the print start's band (ADR 5223) already holds the same calls on CI. A start that grew
would show there first, and in this example where it is run.
