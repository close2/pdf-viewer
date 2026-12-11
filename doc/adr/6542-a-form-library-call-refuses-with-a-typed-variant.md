# 6542 — A form-library call refuses with a typed variant

Session 2792. Status: **accepted**. Context: CLAUDE.md principle 1; review 2315 finding E14; ADR
1578 (the `AF*` library's choices); ADRs 6477 and 6510 (the shape). Code:
`crates/pdf-model/src/aform/{mod,date,printf}.rs`; `crates/pdf-script/src/engine/{bridge,members}.rs`.
Test: `crates/pdf-model/tests/aform.rs`.

## Context

`aform::Refusal` was a `String` in a struct: `Call::format`, `keystroke`, `validate` and
`calculate`, `print_date` and `printf::printf` all refused with one, so a caller could tell an
argument out of range from a function raised at the wrong trigger only by reading the English.
The premise held for `aform`. Failing first: `tests/aform.rs`'s new test did not compile, since
`Refusal` had no variants.

## Decision

`Refusal` keeps its name and becomes a `thiserror` enum, **every sentence kept byte for byte**: the
argument refusals (`DecimalPlaces`, `SeparatorStyle`, `NegativeStyle`, `SpecialFormat`,
`PictureIndex`, `NoPicture`, `NoSuchArithmetic`), the trigger refusals (`OtherTrigger`,
`ServesNoTrigger`, `NotAFormat`, `NotAKeystroke`), `print_date`'s `JapaneseEra`, and `printf`'s
six (`TooFewArguments`, `TooManyArguments`, `NoSeparatorStyle`, `NoSuchConversion`,
`UnendedConversion`, `PastCeiling`).

- **A number is kept as the script gave it**, an `f64`, and written by `number_text` in the
  `Display`, as the sentence wrote it. The enum is therefore `PartialEq` and not `Eq`; nothing
  needed `Eq`.
- `sentence()` is gone: its two callers in `pdf-script` hand a script the `Display`, which is the
  sentence RFC 0008's `NotAllowedError` carries.
- **`xfa::calculate` is not in this decision.** Its `path`, `resolve`, `value` and `set` errors
  are fragments composed into a FormCalc refusal upstream, and typing them reaches
  `calculate/event.rs` and `calculate/activate.rs`; that is the next round's (E14's remainder).

## Consequences

- No function in `pdf_model::aform` refuses with a `String`.
- A sentence reworded, or a refusal moved to another variant, fails `tests/aform.rs` by name.
