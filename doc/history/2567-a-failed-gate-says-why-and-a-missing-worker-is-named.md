# 2567 — A failed gate says why, and a missing worker is named at once

2026-12-06, worked in the worktree `pdf-viewer-lane3`, on branch `round-2567` at `22bf9e6f0`.
Record 2563's left item: other sections of `tools/state.sh` filter the way the launch gate did;
records 2562, 2563 and 2565: window tests failing by timeout on unbuilt worker programs.

- ADR 4749: `run` prints, on a failure, `the gate said why:` and the output's lines its filter
  dropped that have a reason's shape — a panic and up to three message lines, nextest's `FAIL [`,
  `TIMEOUT [` and signal lines, libtest's `test … FAILED`, Cargo's `error:` — each once, at most
  16; with none, the last twenty lines. `prose_line` does the same. A census of the 62 sections
  is the ADR's table: the 43 sections that keep a gate's
  own lines and `tests` now say why; the rest keep every line, print unfiltered, or are no gate.
  `a_failed_gate_says_why_whatever_its_filter_keeps` holds each shape; HEAD prints no reason line.
- ADR 4750: `tools/conformance/test-support/worker_programs.rs`'s `require(&MEDIA)` /
  `require(&TRANSFORM)` searches as production does and panics at once with the program, the
  build command and the variable. Routed: 4 viewer-host player helpers and 4 tests of their own,
  the runner's 3 transform tests, gtk/qt `shown_here`, `played_here` (3 each) and
  `archive_in_the_worker`, ffi `picture_tests` and `archive_tests`, viewer-ui's 7 headless tests.
  `quorra-sound` is spawned by no default test (each uses a recording sink). A drift test in
  viewer-host holds the names to the packages' constants. Trap 10's row and group text say so.
- The plant: both programs unbuilt, the 77 routed tests ran in 0.5 s, 64 failing on
  `worker_programs.rs` by name; a first pass that missed nine took 120 s.

**Gates.** Over viewer-host, viewer-gtk, viewer-qt, viewer-ffi, viewer-ui and conformance: fmt 0,
clippy `-D warnings --all-targets` 0, the gnu lint 0; nextest (workers built) 1530 run, 1528
passed, 2 failed: viewer-gtk `shown_here`'s floating and full-screen clip windows, the two record
2565 named as failing on main for a rendition judged a sound — no file here reaches that; not in
`expected-failures-current.json` (empty), so the difference is those two. rustdoc private of
viewer-host 0; conformance 0; `state.sh --round 2567 launch` 0 (49 banded, 0 outside), `prose
records` 0. Fuzz not owed: no public type changed.

- Left: viewer-gtk's two `shown_here` clip-window tests, failing on main.
