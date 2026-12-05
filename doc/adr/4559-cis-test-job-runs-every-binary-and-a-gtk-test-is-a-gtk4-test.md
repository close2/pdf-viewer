# 4559 — CI's test job runs every binary, and a test that opens a GTK window is a `#[gtk4::test]`

Session 2540. Status: **accepted**. Follows ADR 4537, whose consequences named "the rest of CI's
`test` job behind the first failing binary"; and ADR 3098 (the GTK window is driven on a registered
application, under `#[gtk4::test]` and `xvfb-run`).

## Context

CI's `test` job runs four `cargo test` commands, and `cargo test` stops at the first binary that
fails: run 47484041053 ended at `stream-witness` (ADR 4557), and nothing alphabetically after it,
nor the three commands after the first, had been read since. Run here with `--no-fail-fast` on the
runner's device (`WGPU_BACKEND=vulkan` on Mesa's software Vulkan driver), the four commands
failed in four binaries:

- `raster-gpu --lib`, `render-gpu --test headless_gpu` and `render-raster --test headless_quorra`
  ended in `SIGSEGV`. **They are this machine's, not the code's**: the run was under
  `tools/bounded.sh`, whose `RLIMIT_DATA` of 12 GiB a software Vulkan device at thirty-two test
  threads passes, and Mesa answers a refused allocation with a crash ("double free or corruption",
  then `SIGSEGV`, three runs in three under `ulimit -d` of 12 GiB). Without the limit all three pass,
  at thirty-two threads and at the runner's four.
- `viewer-gtk --lib` ended in `SIGSEGV` beside GLib's "cannot add interface type 'GtkAccessible'
  to type 'GtkWidget'". **That one is the code's.** `#[gtk4::test]` runs a test on the one thread
  GTK was initialised on, one test at a time; a plain `#[test]` runs on a thread of libtest's pool,
  beside it. Two tests that open a GTK window were plain `#[test]`s —
  `shown_here::a_movie_s_poster_is_held_up_until_it_plays_in_the_gtk_window` and
  `chrome_tests::a_refused_save_puts_up_the_fresh_copy_chooser_with_both_copies_and_cancel_writes_nothing`
  — so `cargo test` built GTK's types from two threads at once. A round's `cargo nextest` gives each
  test a process of its own, which is why no local gate saw it.

## Decision

1. **Each of CI's four test commands takes `--no-fail-fast`**, so one failing binary no longer
   hides the rest: the job's red then lists every failure in one run.
2. **The two tests are `#[gtk4::test]`s**, as every other test that opens a window in the crate is.

## Consequences

A run of `viewer-gtk`'s library tests in one process, as CI's `cargo test` does, also needs no
session bus beside it: with one, each test's anonymous application exports the same object path on
it, and every test after the first is refused ("An object is already exported for the interface
org.gtk.Application"). The runner has none; here, `DBUS_SESSION_BUS_ADDRESS=disabled:` and an empty
`XDG_RUNTIME_DIR` stand for it.
