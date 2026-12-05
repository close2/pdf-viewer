# 2540 — CI's test job runs to its end, and Miri finishes inside its ceiling

2026-12-05, worktree `pdf-viewer-lane5` on main at `4cdab2f58`. ADRs 4557, 4558, 4559.

- **`stream-witness`'s over-send** (ADR 4557). The witness sent its forty items and went back to its
  request loop, read the host's next grant (kind 244) as a request it does not answer, and exited
  1; the host, after two granted items, wrote its stop into that exited worker and reported the
  death before it read the ungranted item. A race between the worker's exit and two reads and a
  write: here the host won, on the two-core runner it lost. A 50 ms hold per item in the test
  reproduces it 11 of 11; the over-sender now stays in its stream reading the grants it ignores,
  and with the hold kept passes 40 of 40, 20 of 20 under `taskset -c 3`, and on the runner.
- **CI's test command with `--no-fail-fast`** (ADR 4559), here on lavapipe and on the runner
  (47496759832): the workspace and the script engine pass whole. `viewer-gtk`'s library, run in one
  process as `cargo test` does, had three defects nextest's process per test hides: two window
  tests were plain `#[test]`s (GTK initialised from two threads, `SIGSEGV`); every window test's
  application was anonymous, so on a machine with a session bus the second of a run was refused
  `/org/gtk/Application/anonymous`; and the print tests turned the loop "until idle", which an
  earlier test's window never let it be — the runner's job hit its 45 minutes there. Fixed: the
  two are `#[gtk4::test]`s, `host::test_application::registered()` gives each application an
  identifier of its own, and the print tests' turn is bounded at two seconds; 53 of 53 in 23–25 s,
  four runs with the bus present. The four commands take `--no-fail-fast`; the whole job passed on
  the runner in 43 minutes (47505318618), and its ceiling is 90.
- **Not the code's**: `raster-gpu`, `render-gpu`'s `headless_gpu` and `render-raster`'s
  `headless_quorra` ended in `SIGSEGV` here only under `tools/bounded.sh`'s 12 GiB `RLIMIT_DATA`,
  which Mesa's software Vulkan at thirty-two test threads exceeds and answers with a crash (3 of 3
  under `ulimit -d`); all pass without it and on the runner.
- **`pdf-syntax`'s `object.rs`** quotes the private `EMPTY_MAP` rather than linking it from public docs.
- **Miri (`pdf-render`)** (ADR 4558): a growth, not a hang — the log's last test line is two minutes
  in, and the next test by name, `dash_bound`'s `a_pattern_past_the_bound_off_the_page_is_cut_on_it`,
  builds ten million dashes in its oracle; `every_piece_of_a_cut_subpath_keeps_its_phase` builds
  twenty-four million. Both came with `416c024e8` on 2026-11-23, after Miri's last success (28
  min). Both are `cfg_attr(miri, ignore)`; on the runner the job passed in 30 minutes, 311 passed
  and 18 ignored. The 75-minute ceiling stays.
- **CI runs**: `ci/round-2540-1` (pushed with stray submodule pointers, never dispatched),
  `-2` (47496759832), `-3` (47501887190, an unused import the tree had since lost), `-4` (47505318618).

**Gates.** Over `stream-witness`, `pdf-render`, `pdf-syntax`, `viewer-gtk`: fmt 0; clippy `-D warnings
--all-targets` 0; nextest `--lib --bins --tests` 917 passed, 0 failed (manifest: 0 expected); rustdoc
`-D warnings` private 0 and `pdf-syntax` public 0; `platform-check.sh --lint x86_64-pc-windows-gnu`
0; conformance 0 (the final tree; its earlier run missed only this paragraph).
