# 2641 — The in-process window opens on its panel, and the confined window plays a sound

2026-12-09, `pdf-viewer-lane5`, branch `round-2641` on round 2639's `a49c54109` (main `0049b28ab`:
neither round 2639 nor round 2635 has merged, so `runnable.rs` still waits).

- **The defect (ADR 5333)**: the in-process GTK window built its splitter with the notebook in it, so
  every document opened with its panel. That showed a document naming no panel, opened a collection on
  the contents tab, and showed a collection whose `/View` is `H` ("initially hidden"). Now the window
  starts with no panel. `show_the_page_mode` keeps Table 29's mode, and `open_on_the_asked_panel`
  reads `Tab::at_opening` from the `Query::Collection` answer the panel build already asks for. So
  the collection is not asked twice, and nothing new is asked in front of page one. The mode is taken
  once, so a tab brought back keeps what its reader left.
- **Media through the worker (ADR 5334)**: `confined/media.rs`. `Event::Media` is decided at
  `--media-files=` by `handing_here` or `handing_without_helper`. A sound is played by a `Sounds` of
  the tab's own, which uses `pdf-media-worker` confined and the `quorra-sound` helper. Any other clip
  is handed through the portal, with `PortalCalls` failures said at a look, and `Ask` uses the
  in-process dialogue. `Event::OperateMedia` reaches `Sounds::operate`. The opening sends
  `Command::PlaysHere`. Escape stops a sound before it ends the worker, the title carries
  `Sounds::title`, and a sound in one tab stops the others'. Pictures and posters are not on it yet.
- **Tests**: six in `host::opening_panel_tests`, one per case; three failed on the old window.
  `confined::tests::media` has four tests: play and Escape, refusal, pause/resume/stop, and a stop
  with no effect. Planted: an `Event::Media` not acted on fails at "said the sound was sounding", and
  an Escape that aborts fails at "said the sound was stopped".
- `sounding.rs` and `worker_programs.rs` are included once at `viewer-gtk`'s root. Clippy's
  `duplicate_mod` refuses a second include, and the files' `pub(super)` items reach the whole crate
  from there.
- **Ledger**: §12.3.5.1, §7.7.2, §13.3 and §12.6.4.14 stay `implemented`, and gain these tests and code.
  `doc/todo/15`'s row 1 is now a clip's pictures, then §13.4's poster, then scripts.

**Gates.** Over `-p viewer-gtk -p viewer-qt` (`viewer-qt` is the one reverse dependent): fmt 0,
clippy `-D warnings --all-targets` 0, bins 0. Nextest under `xvfb-run -a`: 217 of 217 passed, 2
skipped, and the difference against `expected-failures-current.json` is none. `viewer-gtk --lib` 0
(112 passed), rustdoc 0 after one `\[n]` escape, fuzz check 0. Conformance 0 (511 passed). It was run
again after the first run failed on this record, which had no Gates paragraph yet. `state.sh toolkit-launch`: Qt 0. GTK 101 at load 11 to 14,
where processor page one was 21.7 ms against a band edge of 21.5. Two reruns gave 0 (19.6 and 20.4 ms).
The control, opening with the panel as before, gave 101 (window 214 ms, page one 23.6 ms).

**Habit.** Put `ulimit -c unlimited` on the device tests only (ADR 5319), not on the whole gate
script. Under it, conformance's children that abort on purpose left two cores in `tools/conformance/`.
