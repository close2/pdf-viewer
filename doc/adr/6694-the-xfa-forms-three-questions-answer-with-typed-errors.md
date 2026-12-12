# 6694 — The XFA form's three questions answer with typed errors

Session 2811. Status: **accepted**. Context: CLAUDE.md principle 1 (every error typed); review 2315
finding E14; ADR 6565; `doc/questions/A2296`. Code: `crates/pdf-model/src/xfa/calculate.rs`
(`Step::path`, `Form::resolve`, `Form::set`, `FormAnswers`), `crates/pdf-model/src/xfa/calculate/refused.rs`
(`PathError`, `EventError`, `FormError`), `crates/pdf-model/src/xfa/calculate/event.rs`,
`crates/pdf-model/src/xfa/calculate/activate.rs`, `crates/viewer-confined/src/relay.rs`,
`crates/viewer-confined/src/window_runners.rs`, `crates/pdf-script-worker/src/client.rs`,
`crates/pdf-script/src/engine/xfa.rs` (`som`). Tests: the
variant tests in `crates/pdf-model/tests/xfa_datasets.rs`; `crates/viewer-core/tests/script_form.rs`;
`crates/viewer-core/tests/document_trigger_timing_residual_audit.rs`, adapted under A2296.

## Context

ADR 6565 typed the rest of E14 and kept the form-question family out of the tree, because the owner's
audit test `document_trigger_timing_residual_audit.rs` composes `Step::path`, `Form::resolve` and
`Form::set` through `String` into `Ran::outcome`. The owner answered Q2296: the round landing the
change may adapt that test with `.map_err(|error| error.to_string())` at the runner calls, every
assertion, input and expected outcome unchanged. The premise held; the kept change's variant tests
failed first when it was built.

## Decision

- **Round 2795's change lands** (`PathError`, `EventError`, `FormError`), every sentence byte for byte
  the one it replaced. `FormAnswers` answers `FormError`; a form reached over a channel says the
  channel's failure as `FormError::Unasked`, its words unchanged.
- **`Ran::outcome` stays a sentence.** A runner is a script language's interpreter, whose refusal is
  the script's own error message, and A2296's adaptation — the runner turning the typed error into
  its refusal with `to_string` — is the shape the owner agreed; a typed `outcome` would not take it.
- **The two wires stay sentences.** `viewer-confined`'s form answers and the script worker's carry
  `String`, so `relay::answered_from` and the script worker's client turn the error into its sentence
  where it is encoded, and the window's `AskedForm` hands the sentence back as `FormError::Unasked`.
  Carrying the variants across would need a codec for `FormError` and `EventError` on both wires; it
  is left by name.
- `pdf-script`'s `som`, whose refusal a script is thrown, keeps its sentence the same way.
- `viewer-core`'s `script_form` test and the owner's audit test map at the runner calls.

## Consequences

- A caller of `Form::resolve` or `Form::set` in this process tells a refused path from a missing
  container by its variant.
- Across a process boundary the variant is not yet carried; the sentence is.
