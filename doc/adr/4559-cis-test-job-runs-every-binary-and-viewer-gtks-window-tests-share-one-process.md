# 4559 — CI's test job runs every binary, and `viewer-gtk`'s window tests can share one process

Session 2540. Status: **accepted**. Follows ADR 4537, whose consequences named "the rest of CI's
`test` job behind the first failing binary"; and ADR 3098 (the GTK window is driven on a registered
application, under `#[gtk4::test]` and `xvfb-run`).

## Context

CI's `test` job runs four `cargo test` commands, and `cargo test` stops at the first binary that
fails: run 47484041053 ended at `stream-witness` (ADR 4557), and what lay behind it had not been
read. Run with `--no-fail-fast`, here on the runner's device (Mesa's software Vulkan) and on the
runner itself (run 47496759832), the first two commands pass whole. The third,
`viewer-gtk`, does not, and for reasons a round's `cargo nextest` cannot see: nextest gives each
test a process, and `cargo test` runs the crate's library tests in one.

1. **Two tests that open a window were plain `#[test]`s** —
   `shown_here::a_movie_s_poster_is_held_up_until_it_plays_in_the_gtk_window` and
   `chrome_tests::a_refused_save_puts_up_the_fresh_copy_chooser_with_both_copies_and_cancel_writes_nothing`.
   `#[gtk4::test]` runs a test on the one thread GTK was initialised on; a plain test runs on
   libtest's pool beside it, and gtk-rs panics — "Attempted to initialize GTK from two different
   threads" — inside a function that cannot unwind, so the process ends in `SIGSEGV`.
2. **Every window test's application was anonymous.** Where a session bus exists — the runner has
   one — registering exports an application at a path made from its identifier, and every
   anonymous application is given `/org/gtk/Application/anonymous`. The second of a run was refused
   it ("An object is already exported"), and every window test after the first failed on the
   runner.
3. **The print tests turned the loop until idle**, unbounded: with earlier tests' windows still on
   the loop, it was never idle, and the job reached its 45-minute ceiling inside that loop.

Here, the three `SIGSEGV`s of `raster-gpu`, `render-gpu` and `render-raster` under
`tools/bounded.sh` were not the code's: its 12 GiB `RLIMIT_DATA` refuses a software Vulkan device at
thirty-two test threads an allocation, and Mesa crashes on the refusal (three in three under
`ulimit -d`; all three pass without it, and on the runner).

## Decision

1. **Each of CI's four test commands takes `--no-fail-fast`**, so the job's red lists every failure
   in one run; and the job's ceiling moves from 45 minutes to 90, twice the 43 minutes the whole
   job took on the runner once it ran every binary (run 47505318618).
2. **The two tests are `#[gtk4::test]`s**, as every other window test of the crate is.
3. **A window test's application is `host::test_application::registered()`**: `quorra-gtk`'s flags
   and an identifier of its own, so no two in a process share a path, and `NON_UNIQUE` still asks
   the bus for no name.
4. **The print tests' turn is until idle or two seconds**, whichever is first.

## Consequences

`cargo test -p viewer-gtk` passes in one process here with the session bus present, 53 of 53 in
four runs of 23–25 s each, where the same run had not finished in 25 minutes; on the runner (run
47505318618, branch `ci/round-2540-4`) the whole `test` job passed, `viewer-gtk`'s 53 in 21 s.
