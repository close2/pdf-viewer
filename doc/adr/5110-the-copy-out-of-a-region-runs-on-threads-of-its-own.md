# 5110 — The copy out of a region runs on threads of its own

Status: **accepted and built** (`pdf_sandbox::region::copied_out`). `CLAUDE.md` principles 2 and 3;
ADRs 4502, 4503, 4909.

## Context

Round 2613's `safedocs survey` of `batch4` (`LIBRE_OFFICE` and `OOO`, 7131 documents) stopped
reading after about five minutes of processor time and stayed stopped: no byte read in twenty
seconds, every thread parked on a futex, every worker waiting for a request. The backtrace has all
four rayon threads in `Sandbox::take`, called from `pdf_model::image::dct::jpeg_of`, and three of
them inside `Region::take`'s parallel copy-out (`par_chunks_mut(…).all(…)`), with the decode that
waits stolen beneath it.

The cycle: a thread takes a worker from the pool (ADR 4909) and, while it holds it, copies the
answer out of the region on rayon's pool. A thread blocked in a rayon join runs whatever job it
can find, and on a page of images that is another image's decode, which asks the pool for a
worker. When every worker is held by a frame suspended beneath such a steal, none is handed back,
and nothing wakes the condition variable they all wait on. A page that does this never finishes:
in the viewer, a page that never draws.

## Decision

The copy out of a region is spread over scoped threads of its own (`std::thread::scope`), as many
as rayon's pool has, in parts of at least a mebibyte, with the first part copied on the calling
thread. A scoped thread belongs to no pool and runs no job but its own part, so the thread that
holds the worker runs nothing that can ask for one. The spread itself stays, for ADR 4502's
reason: one thread is one core's memory bandwidth on an 80-megabyte raster, and the spread copy
measured 8 ms faster there.

The rule is wider than this function: **no frame that holds one of the sandbox's workers may block
inside rayon.** `Region::take` was the only such frame in the parent; the worker's own copy into
the region (`protocol::encode_response_into`) runs in the worker process, which takes no worker.

## Consequences

- `region::tests::the_copy_out_of_a_region_runs_no_job_of_the_pool` feeds a two-thread pool's
  queue from outside it while copies run and fails if a queued job runs on a copying thread: on the
  rayon copy it failed three runs of three, and it passes on this one.
- A copy spawns up to `current_num_threads() − 1` threads, tens of microseconds, against copies of
  a mebibyte and more; a copy of at most a mebibyte spawns none.
- The `batch4` survey completes on this tree.

## What would change this

A copy-out that is no longer reached while a worker is held — the region handed to the image
without a copy, which ADR 4502 left open — would make this function's threads unnecessary.
