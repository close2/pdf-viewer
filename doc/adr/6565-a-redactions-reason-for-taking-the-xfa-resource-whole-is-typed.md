# 6565 — A redaction's reason for taking the XFA resource whole is typed

Session 2795. Status: **accepted**. Context: CLAUDE.md principle 1; review 2315 finding E14's remainder;
ADRs 6541 and 6542 (the shape); ADR 4408 and A834 (the reasons themselves); Q2296. Code:
`crates/pdf-model/src/xfa/redaction.rs`, `crates/pdf-transform/src/redact/xfa.rs`.

## Context

`xfa::redacted` answers `Redacted::Whole(String)` where it cannot find every place the XFA resource
holds a removed field's value, and its four private steps refused with `Result<_, String>`. A caller
could tell `/NeedsRendering` from a packet stated twice, or a kept field sharing the data value, only by
reading the English. The premise held. Failing first: the redaction tests, rewritten to compare variants,
did not compile, since `Unclearable` did not exist.

The rest of the remainder — `Step::path`, `Form::resolve` and `Form::set`, the `FormAnswers` questions
and `calculate/event.rs` — was typed too, and does not land, nor does `Ran::outcome`: an owner audit test,
`viewer-core/tests/document_trigger_timing_residual_audit.rs`, composes the three calls through
`String` and hands the result to `Ran::outcome`, and the round rules forbid editing it (Q2296).

## Decision

`Redacted::Whole` carries **`Unclearable`**, a `thiserror` enum of seventeen variants, **every
sentence kept byte for byte**: `NeedsRendering`, `NotAResource`, `Dynamic` (the template reader's
reason), `Prototyped`, `ConfigNotFollowed`, `NoTemplate`, `NoFormElement`, `PacketTwice`,
`NoSuchField`, `DataUnbound`, `FormPathMissed`, `SharedData` and `KeptUnfollowed`, and four that carry
their source whole: `Unread` and `PacketUnread` (`PacketError`), `ConfigUnread` (`PacketError`, its
sentence the source's with the clause on mapping rules), and `Catalog` (`SyntaxError`).

- **Two variants keep another reader's words.** `ConfigNotFollowed` holds `Config::unfollowed`'s
  sentence and `DataUnbound`/`KeptUnfollowed` the template reader's `Unbindable`, a `&'static str`:
  both are `xfa-form`'s own answers, typed there or not at all.
- `pdf-transform`'s `Reach::Whole` carries the variant to `whole_detail`, the one place it becomes the
  report's sentence.
- **The form-question family waits on Q2296.** Its built types (`PathError`, `EventError`,
  `FormError`) are kept outside the tree as a patch; the round that lands them adapts the audit test
  if the owner agrees, and the confined form wire (`viewer-confined`'s `form_calls`) carries them
  typed, since both of its ends are this program's.

## Consequences

- `xfa::redacted` refuses with no `String`; a reason reworded or moved to another variant fails the
  redaction tests by name.
- Under `pdf_model::xfa`, `calculate`'s three questions, `event.rs` and `Ran::outcome` still answer in
  sentences until Q2296 is answered.
