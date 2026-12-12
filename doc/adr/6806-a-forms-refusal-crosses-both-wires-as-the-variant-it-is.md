# 6806 — A form's refusal crosses both wires as the variant it is

Session 2825. Status: **accepted**. Context: CLAUDE.md principle 1 (every error typed); review 2315
finding E14; ADRs 2524, 5501, 6694; `doc/questions/A2296`. Code:
`crates/pdf-script-worker/src/form_wire.rs` and `form_wire/refusal.rs`, `client.rs` (`answer_form`,
`told`), `worker/form.rs`, `wire.rs` (`VERSION`); `crates/viewer-confined/src/protocol/form_calls.rs`
and `form_calls/refusal.rs`, `relay.rs` (`answered_from`), `window_runners.rs` (`AskedForm`). Tests:
each `refusal::tests` module's `every_refusal_comes_back_as_it_went` and
`an_unknown_tag_is_refused_by_name`; `form_wire`'s `a_refusals_text_is_held_to_the_sentence_bound`.

## Context

ADR 6694 typed the form's three questions (`FormError`, `EventError`) and left both wires carrying
the refusal's sentence: the host turned the error into words where it encoded the answer, and the
confined window handed them back as `FormError::Unasked`. So a runner across either boundary could
not tell a missing container from a refused path. The premise held. `Ran::outcome` stays a sentence
(ADR 6694, A2296): this decision is the wire, not the runner.

## Decision

- **Each wire encodes `FormError` as a tag byte and its fields**, `EventError` nested under its own
  tag, a container's `Class` as its index; a text in the wire's own form, a number as eight bytes.
  The two codecs are each wire's own, written in that wire's primitives, because the two protocols
  share no framing and neither crate depends on the other; putting one codec in `pdf-model` would
  give the model crate a wire format.
- **A tag no encoding uses is refused by the name of what it tags**: `WireError::Invalid("form
  refusal" | "event refusal" | "container class")` on the script worker's wire,
  `ProtocolError::Unrecognised` with `what` on the confined one.
- **A refusal a host makes itself** — a bound of the script worker's wire, a channel that failed —
  crosses as `FormError::Unasked` with its sentence. On the script worker's wire every text is cut to
  `MAX_SENTENCE_BYTES` as it is written and refused past it as it is read.
- **The script worker's `VERSION` goes from 2 to 3**, so a worker built before this refuses a run
  rather than misread an answer (trap 10's stale worker, said by name).
- Every `Display` is unchanged, so the words a script is thrown are the same byte for byte; the
  worker composes them where it throws.

## Consequences

- A runner on the far side of either boundary receives the form's own variant.
- A variant added to `FormError` or `EventError` fails to compile in both codecs and both tests'
  lists until it is given a tag.
