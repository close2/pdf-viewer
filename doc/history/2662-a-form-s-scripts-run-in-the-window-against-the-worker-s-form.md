# 2662 — A form's scripts run in the window against the worker's form

2026-12-09, `pdf-viewer-lane5`, branch `round-2662` on `6d4c1d049` (`round-2660`).

- **A form's scripts through the confined worker (ADR 5501).** `doc/todo/15`'s first item. An XFA
  form's script runs in the window's runner and its form stays in the worker: the three questions a
  script asks — `pdf_model::xfa::FormAnswers`' `resolve`, `value`, `set` — cross back as
  `FRAME_FORM_QUESTION`, answered from the worker's form as `FRAME_FORM_ANSWER`, inside the run's
  `FRAME_SCRIPT` call; `form_runs_note` crosses too. `ScriptRunner` gained
  `run_form_script_asking` (default: refuse), and `run_form_script` hands its `Form` there, so the
  owner's audit test that implements the old method is untouched. `PDFVCF25`.
- **Tests.** Through the worker against the in-process viewer, same document and keystrokes: a
  hybrid form's `FormCalc` and JavaScript calculations and a JavaScript assignment to another field
  leave equal fields at `on`; at `warn` the reports, the runner's note included, are equal; the GTK
  window hears the in-process fields. Plants: the relay refusing every form run (both worker tests
  and the GTK test fail), the note withheld (the `warn` test fails), the window's assignment
  answered without asking (both fail); each reversed.
- **Ledger**: no row moves; no clause's reading changed. No owner audit file edited.
- **Left**: `doc/todo/15`'s list is empty. Next is `--confined` as the default, which A1128 makes
  wait on `launch_path` and `turn_path` measured on the device; not started.

**Gates.** Over `-p pdf-model -p pdf-script -p pdf-script-worker -p viewer-core -p viewer-host -p
viewer-confined -p viewer-gtk`: fmt 0 and clippy `-D warnings --all-targets` 0,
`platform-check.sh --lint x86_64-pc-windows-gnu` 0, worker bins 0 (`pdf-sandbox`, `viewer-confined`,
`pdf-transform`, `pdf-media-worker`, `pdf-vfs`, `pdf-script-worker --features engine`); nextest
`--lib --bins --tests -j 8` under `xvfb-run -a` 0, no difference against
`expected-failures-current.json`; `cargo test -p viewer-gtk --lib` under `xvfb-run -a` 0;
`pdf-script-worker --features engine` clippy 0 and nextest 0 (61 passed, 1 skipped); rustdoc `-D
warnings --document-private-items` 0 for each; `cd fuzz && cargo check --bins` 0 (`pdf-model`'s
public trait gained a method); conformance 0 once this paragraph was written. A first run failed the
GTK test on its in-process viewport (the quads differed, the values did not) and XFA 3.3's citation
gate on a fixture comment's backticks beside a page; both are the tests', fixed.

**Habit.** After a plant in `viewer-confined` is reversed, rebuild its bins too, not only
`pdf-script-worker`'s: `cargo test -p viewer-gtk --lib` builds neither, and a stale `pdf-view-worker`
is refused at its greeting and reads as a window that never settles.
