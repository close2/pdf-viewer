# 2754 — The launch path measured as a person meets it

2026-12-10, `pdf-viewer-lane3`, `round-2754` on main `f464b3a70`; ADRs 6237, 6238, 6239.

- **P10, the cold shader cache** (ADR 6237). `launch_path` runs the bring-up child and the
  calibration document's first-page child again as `+cold-shaders`. Each child gets an empty
  directory under `MESA_SHADER_CACHE_DIR`, `XDG_CACHE_HOME` and `__GL_SHADER_DISK_CACHE_PATH`, and
  a figure is judged only where the driver wrote into it. On the RX 580, at loads of 40 to 54, the
  quickest of nine read 242.9 to 283.0 ms for page one against 94.3 to 110.8 warm. Bring-up read
  68.0 to 76.7 against 57.1 to 71.9. Every child wrote 3.7 MiB. Bands are `206.4 .. 339.6` and
  `57.7 .. 92.0`, taken above the ceiling and said so. The other two machines state `none`.
- **P04, the window's own stages** (ADR 6238). The new gate `tests/window_stages.rs` reads
  `quorra --trace=launch`'s table from nine windows under `Xvfb`. It bands `window_stages_ms`
  (arguments, chrome fonts, window state, event loop, window, surface) and `panel_lists_ms`. The
  display, cores and load helpers moved into `toolkit_launch/launch_machine.rs`, shared with the
  toolkit gate. The new `window state` step shows `App::new` at 0.01 ms, so `EventLoop::new` is the
  window's cost: 45 to 175 ms. Bands come from one kept reading (`186.0 .. 262.7`, `0.46 .. 0.66`).
  Five runs above the ceiling kept nothing. `bands.sh`, `bands.py`, `batch.sh` (`t2-window_stages`),
  `state.sh` and `doc/todo/02` carry the new gate.
- **P05 and P06, kept** (ADR 6239). `chrome fonts` read 2.4 to 3.2 ms and `panel lists` 0.47 to
  0.79 ms, against a first present of 147 to 395 ms. Neither costs enough to move; both are banded.
- **Queue**: Q020's four lines marked FIXED r2754. **Ledger**: no clause touched. **Owner audit
  files**: none edited.

**Gates.** `final.sh` (`-p viewer-ui`; added: clippy of `viewer-gtk`'s and `viewer-qt`'s tests for
the split, the launch gate and the window gate). Run 1: fmt 0, clippy 101 (`hold` 102 lines),
toolkit 0, bins 0, nextest 100, rustdoc 0, conformance 100, launch 0 (49 banded, 0 outside), window
0 (not judged, load 89). Nextest's one failure was `quorra-transform-worker` unbuilt, the template's
bins line, which now builds `quorra-transform`. Conformance's five were this round's: a gate's
`ceiling`, the sandbox call's name, this paragraph, two teaching stages, and scratch paths in the
ADRs. Each was fixed, and the stages were re-read unchanged and stamped.
Run 2 on the final source: all nine 0, with nextest at 181 passed. The window gate was judged at
load 33: 206.91 and 0.65, both inside. The cold-cache lines printed 315.8 and 82.5 ms, unjudged in
the counted half. Audit difference: 0 failed against 0 expected.

**Left**: a quiet `tools/bands.sh retake` for all four new bands. `EventLoop::new` is the window's
next lever. Measure the panel's lists on a portfolio.
