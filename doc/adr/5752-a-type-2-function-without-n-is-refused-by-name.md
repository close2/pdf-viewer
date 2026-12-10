# 5752 — A type 2 function without `/N` is refused by name

Session 2693. Status: **accepted** and **built**. Context: ISO 32000-2 §7.10.3 (Table 40).
Code: `crates/pdf-colour/src/function.rs` (`Function::parse_exponential`).
Test: `pdf-colour` `function::tests::a_type_2_function_without_its_required_exponent_is_refused_by_name`.

## Context

`parse_exponential` read an absent or non-numeric `/N` as 1 and reported nothing (found by round
2686). Table 40 gives `/C0` and `/C1` defaults and gives `/N` none: "( Required ) The interpolation
exponent".

## Decision

A type 2 function whose `/N` is absent or is not a number is `FunctionError::Malformed`, with a
detail naming `/N` and Table 40 — the refusal the parser already makes for a missing `/Domain`,
`/Size` or a sampled function's `/Range`. Reading it as 1 would be drawing a curve the file never
stated, and a default the table withholds is not this reader's to supply. The refusal travels as
every other malformed function's does, so its consumer reports it.

## Consequences

A workspace census found no fixture relying on the old reading. The corpus gate is the check that
no real file does; a file that does is drawn as its other malformed functions are, and said.
