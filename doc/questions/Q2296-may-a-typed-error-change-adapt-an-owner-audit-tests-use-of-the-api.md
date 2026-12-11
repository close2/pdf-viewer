# Q2296 — May a typed-error change adapt an owner audit test's use of the API it types?

Source: round 2795; review 2315 finding E14; ADR 6565; A875 (the nearest standing answer).
Status: **open** — answered when `A2296-may-a-typed-error-change-adapt-an-owner-audit-tests-use-of-the-api.md` exists beside this file.

## What was found

Review 2315's E14 asks that `pdf_model::xfa`'s `Step::path`, `Form::resolve` and `Form::set` stop
returning `Result<_, String>`, and round 2792 added `calculate/event.rs` and `Ran::outcome` to the same
family. Round 2795 built the change: `PathError` (nine variants), `EventError` (sixteen) and `FormError`
(nine, `EventError` among them), every message byte for byte, with a test asserting their variants
and sentences. `pdf-model` compiles and the test passes.

It cannot land as it stands, because one of the owner's audit tests does not compile against it:
`crates/viewer-core/tests/document_trigger_timing_residual_audit.rs`. Its `XFA-preSave` runner chains
the three calls through one error type and hands the chain's error to `Ran::outcome`:

```rust
let set = Step::path("$event.cancelAction")
    .and_then(|path| form.resolve(node, &path))
    .and_then(|nodes| {
        let flag = *nodes.first().ok_or("no action is under way")?;
        form.set(flag, Scalar::Number(1.0))
    });
```

That compiles only while all three answer `String`. No typed design keeps it compiling short of one
error type shared by all three calls, convertible from `&str` and equal to `Ran::outcome`'s, which is
not the finding's change.

## Why it needs the owner

The round rules forbid editing an owner audit test to make a change pass. A875 lets a toolchain bump
make lint-form edits to one, every assertion unchanged, and keeps anything else an owner question. A
type change that a finding of the owner's own audit asks for is not a toolchain bump.

## The question

May a round adapt an owner audit test's *use* of an API whose error type a review finding asks to be
typed, by turning each typed error into its sentence where the test's own runner composes a refusal
(`.map_err(|error| error.to_string())` at the three calls and at `Form::set` in its `XFA-postSave`
arm), with every assertion's operands, inputs and expected outcome unchanged and the file listed in the
round's record?

**Recommendation: yes**, on A875's reading extended to this case. The adaptation touches only the
test's double runner, and what the test asserts (the order and timing of the document's triggers) is
untouched.

**Meanwhile** the tree keeps E14's form-question family untyped. The built change is kept outside the
tree as a patch for the round that lands it, with the callers still to adapt (`viewer-confined`'s form
wire and `AskedForm`, `pdf-script-worker`'s client, `viewer-core`'s `script_form` test). The redaction
reasons, which no audit test reaches, were typed in round 2795 (ADR 6565).
