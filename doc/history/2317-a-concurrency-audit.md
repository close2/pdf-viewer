# 2317 — A concurrency audit: threads, locks, channels and nested parallelism

A read-only round on main at `6485f55b4`, built nothing; worked in the `pdf-viewer-audit5` worktree.
It audited every rayon region and thread pool, every lock and file lock, every channel between
threads and processes, the shared statics and atomics, and what a window's thread waits for. The
review is `doc/reviews/2317-concurrency-audit.md`, and its findings are in
`doc/reviews/2317-concurrency-audit/findings.json`: 10 findings, 2 high, 2 medium and 6 low.

- **C01 (high)**: `MAX_FORM_DEPTH`'s stack argument counts one interpretation per 2 MiB stack, but
  where an interpretation runs on a rayon pool thread — `pdf-transform`'s render plan in
  `quorra-transform-worker`, the corpus walks — each nested region inside it (`hear`'s
  `yield_now`, the image decoders, the transparency grid, render-cpu's strips) lets rayon run
  another page's or document's whole interpretation on top of the waiting frame, unboundedly. The
  chain behind ADR 3912's overflow, as the code admits it, is named there; the failing test is the
  proof the ADR did not have.
- **C02 (high)**: the confined host's `reap` waits for a worker that closed its output while holding
  the mutex `cancel` needs, so a worker that closes fd 1 and lives on hangs the host and every
  watchdog — the bound viewer-confined names in place of a deadline.
- **Medium**: `pdf-vfs`'s canceller sits behind the exchange's own lock (C03); the device waits in
  `raster-gpu` and the video path have no timeout, under joins the window's thread makes (C04).
- **Low**: two waiters that keep their own sender alive hang on a panic in unwind builds (C05,
  C06); a check-then-act on `ABANDONED` (C07); an unaccounted, panicking spawn in the confined
  worker (C08); a CMap memo growing with document-stated names (C09); held commands never
  coalesced but for a resize (C10).
- **What holds**: no `.lock().unwrap()` outside tests, no opposite lock orders found, no atomic
  publishing data under `Relaxed`, no process-wide cache keyed by object number, and every wait of
  the window's thread on an opening is bounded.

Three censuses (locks, channels, shared state) went to Sonnet subagents; every flag that became a
finding was re-read here, and the review lists those that did not survive. No owner question.

**Gates.** None ran: the brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory; the round changed
documentation only. No gate ran (0 of 0).
