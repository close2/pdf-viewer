# 5501 — A form's script runs in the window, and asks the worker's form its three questions

Session 2662. Status: **accepted, built**: `doc/todo/15`'s first item, a form's scripts (ADR 2545)
through the confined worker. It moves no ledger row: no clause's reading changed, only where its
script runs. Code: `pdf_model::xfa::FormAnswers` and `ScriptRunner::run_form_script_asking`;
`ScriptWorker`'s conversation in `crates/pdf-script-worker/src/client.rs`;
`crates/viewer-confined/src/protocol/form_calls.rs`, `Relay::run_form_script_asking` and
`Relay::form_runs_note` in `relay.rs`, `AskedForm` in `window_runners.rs`, `Confined::receive`.
Tests: `a_form_s_calculations_through_the_worker_are_the_in_process_ones` and
`at_warn_a_form_s_runs_are_said_as_in_process` in `crates/viewer-confined/tests/scripts.rs`; the GTK
window's `confined::tests::form_scripts`. Context: ADRs 2524, 2545, 5382, 5397, 5447, 5486.

## Context

An XFA form's script — a calculation, a validation, an event's script, `FormCalc` or JavaScript
(XFA 3.3 pages 379 and 412) — is run by `ScriptRunner::run_form_script` against the
`pdf_model::xfa::Form` the view state built from the document. The runner that runs scripts at the
levels that run them is the window's (ADR 5397: the worker can start no process), and the form is
the worker's: it is built from the document's bytes, which only the worker reads. So the relay
answered every form script with the trait's default, "runs no FormCalc", and a hybrid form through
the confined window calculated nothing.

The runner never needed the form whole. `ScriptWorker` already runs a form's script as a
conversation in which the form never crosses (ADR 2524): the script worker asks which containers a
path names, what a container holds, and to assign one, and the host answers from `Form::resolve`,
`Form::value` and `Form::set`. Those three are every callback the runner makes, for every event
(`$event`'s properties are containers of the same numbering, `pdf_model::xfa::Form::value`).

## Decision

1. **The three questions are a trait**, `pdf_model::xfa::FormAnswers`, which `Form` implements by
   calling itself. `ScriptRunner` gains `run_form_script_asking`, taking `&mut dyn FormAnswers`;
   `run_form_script` keeps its signature and by default hands its `Form` there. `ScriptWorker`'s
   conversation, `viewer_host`'s `warn` runner and `viewer_core`'s withheld runner implement the new
   method. Keeping `run_form_script` is deliberate: an implementor written against it — the owner's
   audit tests among them — goes on compiling and meaning what it meant. `value` returns a `Result`
   where `Form::value` does not, because a form asked across a boundary can fail to answer, and a
   failure is said to the script rather than read as null.
2. **The wire.** A run is a `Call::FormRun` on `FRAME_SCRIPT` (the container, the language, the
   steps left, the script); while it is out the window's runner asks the form back, each question a
   `FRAME_FORM_QUESTION` from the window answered from the worker's form as `FRAME_FORM_ANSWER`;
   the call ends with `Answered::FormRan`, the steps and the value or sentence. `form_runs_note`
   crosses as `Call::FormRunsNote`, asked whatever the relay holds, since the note is the level's.
   The greeting moves, `PDFVCF24` to `PDFVCF25`.
3. **Bounds stay the window's.** The count of questions a run may ask (`MAX_QUESTIONS`), the size of
   a value told (`MAX_VALUE_BYTES`), the containers a path may name (`MAX_NODES`) and the deadline
   are `ScriptWorker`'s, applied on the window's side to the answers that cross; the worker reads at
   most `relay::MOST_ANSWER` of a question and holds a path to `Step::MAX_STEPS`; the window reads a
   list's count against the bytes that remain before it allocates.
4. **A question that cannot be put is a link that has failed**, as a call is (ADR 5397): the first
   failure is kept by `AskedForm`, every later question in the run answers it, the run reports it,
   and `Confined::receive` gives it as the exchange's error once the run has answered, so the window
   starts a worker again rather than reading on from a link whose frames it no longer follows.

## Consequences

- At `on` a hybrid form's `FormCalc` and JavaScript calculations, and a JavaScript assignment to
  another field, leave the worker's fields equal to the in-process viewer's after the same document
  and keystrokes; at `warn` the reports are equal, the runner's note included; the GTK window hears
  the same fields. Plants: the relay refusing every form run (both worker tests and the GTK test
  fail), the relay's note withheld (the `warn` test fails), the window's assignment answered without
  asking (the `on` test fails). Record 2662 has the readings.
- `pdf_model`'s public `ScriptRunner` gained a method with a default, and `FormAnswers` is new: no
  implementor elsewhere changed meaning.
- `doc/todo/15`'s list of what the confined window does not do is empty; what follows is
  `--confined` becoming the default, then `viewer-qt`.
