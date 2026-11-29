# 3958 — A clock gate that judged none of its figures exits 3, NOT JUDGED

Session 2347. Status: **accepted**. Context: review 2346 finding Q03; CLAUDE.md principle 2 ("A
regression fails the gate"); ADR 0884 (why a wall-clock gate here says NOT JUDGED rather than
failing).

A gate can fail only on a figure it judged. The turn gate's train of 2026-11-27 read "33 figures
banded, 0 judged, 0 outside" and exited 0, so a page-turn regression could sit behind a run of
unfit children for as long as the children stayed unfit, and the train's record called every such
run green. A run that judged nothing has measured the machine; it is neither a pass nor a failure
of the program, and it now ends in a status of its own.

- `turn_path` ends with 3 when it banded figures and judged none of them; `launch_path` ends with
  3 when its clocks were asked for (`PDFVIEWER_LAUNCH_CLOCKS`) and none of its clock figures was
  judged. Each prints `<gate>: NOT JUDGED — <why>` first. Both come after every assertion, so a
  figure outside its band still fails the run as a failure (101).
- The shared code is `tools/conformance/test-support/not_judged.rs`. It writes the line to the
  process's own standard output, because the harness's capture is lost at an exit, and `cargo
  test` passes the 3 through unchanged.
- 3 because no run already uses it: 0 a pass, 1 and 101 a failure, 64 a usage error, 75 a
  refused fork, 137 a kill.
- `tools/state.sh`'s `run` prints `✗ the gate exited 3: NOT JUDGED — it judged none of its
  figures` on the section where the gate printed its NOT JUDGED line. It keeps that apart from
  the failure status, and the script exits 3 only when nothing failed. A 3 without the line is an
  ordinary failure. The train's red-section column reads the line as it reads any `✗`.

A round's counted run of the launch gate (no `PDFVIEWER_LAUNCH_CLOCKS`) still judges only the
counted figures and still passes. Its clocks are not measured, which is the owner's A29, not a
run that judged nothing. Test: `state_sections::a_gate_that_judged_nothing_exits_three_and_is_named_not_judged`.
