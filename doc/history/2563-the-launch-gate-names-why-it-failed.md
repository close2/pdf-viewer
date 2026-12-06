# 2563 — The launch gate names why it failed, and its script stage finishes under load

2026-12-06, worked in the worktree `pdf-viewer-lane3`, on branch `round-2563` at `68b0f1cef`.
Record 2558's Gates paragraph: `state.sh launch` exited 101 four times in two days with "0 outside".

- The cause, reproduced: the example `script_first_run` counted the first run under
  `Budget::FIELD_EVENT`, whose 100 ms `wall` the engine checks between fixed step slices. Under
  `callgrind` at a load of 49 to 61 (48 bounded busy loops on 32 cores) HEAD's example read
  `finished=0` six times in six on `bug1815476.pdf`; unloaded `finished=1`. The open sequence's
  one-second deadline cut the same runs' `runs` from 3 to 1 or 2.
- ADR 4729: the example runs with the wall ceiling lifted (`Duration::MAX` through
  `std::hint::black_box`) and `hold_sequences_to(Duration::MAX)`; every step-type ceiling stays.
  Without the hint the constant was folded and the collected total fell 1 786 instructions (2 952 171
  against 2 953 957); with it 2 953 984, `finished=1 runs=3` unloaded and at a load of 200. The gate's
  own-object counts are unchanged (1931.6, 2376.6, 1453.6 thousand); no band moved.
- ADR 4730: every complaint other than a figure outside its band is printed as `launch-path: FAILED
  <reason>` before the band loop, the summary gains `<n> failed otherwise`, and the section's filter
  keeps `panicked at`. `read_counted_stage` and `failure_line` are pure, with three tests that run in
  every workspace run (`a_script_stage_that_did_not_finish_is_named_on_a_report_line` and two more).
  They are new functions, so their failing first is HEAD's logs: a 101 printing no reason.

**Gates.** Over viewer-ui and pdf-script-worker (with `engine`): fmt, clippy `-D warnings
--all-targets`, the Windows lint and rustdoc exit 0; nextest 228 passed, 6 failed on the first run
(the media and conversion workers unbuilt: `pdf-media-worker`, `pdf-transform --bins`), all 6 passed
once built, so the difference against `expected-failures-current.json`'s empty list is none;
conformance exit 0; `state.sh launch` exit 0 three times, at loads 76, 81 (48 busy loops) and 28,
each 0 outside and 0 failed otherwise. Fuzz not owed: no public type changed.

- Left: other sections of `tools/state.sh` filter the same way; a gate there that fails through its
  panic alone prints the same bare status (the `run` helper's tail shows only when nothing matched).
