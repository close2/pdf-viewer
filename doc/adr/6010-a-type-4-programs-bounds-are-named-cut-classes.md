# 6010 — A type 4 program's two bounds are cut classes named like the function tree's

Session 2725. Status: **accepted** and **built**. Context: ISO 32000-2 §7.10.5; CLAUDE.md
principles 1 and 3; review 2495 findings L03 and L05; ADRs 5687, 5810, 5958;
`doc/questions/A1746`. Code: `crates/pdf-colour/src/function.rs`
(`FUNCTION_PROGRAM_BYTES`, `FUNCTION_PROGRAM_INSTRUCTIONS`, `push`, `instructions_cut`,
`program_bytes_cut`), `crates/pdf-archive/src/repairs.rs` (`CUTS`). Tests: `pdf-model`
`syntax_suite` `hostile_functions::a_program_past_the_instruction_bound_is_a_named_cut`,
`a_program_stream_past_its_bound_is_refused_before_it_is_inflated`.

## Context

A program past `MAX_INSTRUCTIONS` (2^16) was refused as `FunctionError::Malformed`, with no
bound class, so no report could tell this reader's limit from a broken program. Round 2719's
trap applied beside it: the decode bound `MAX_PROGRAM_BYTES` refused the same way before the
instruction bound was ever reached.

## Decision

Both are cut classes, `colour/function-program-bytes` and `colour/function-program-instructions`,
recorded on the document's channel and returned as `FunctionError::Cut`, listed in
`pdf-archive`'s `CUTS`. A program whose filters will not decode at all is the file's and stays
`Malformed`. A prefix of a program is a different program, so both still refuse the program
whole (ADR 5687).

## Consequences

- `hostile_functions`' L03 test asserted the old wording; it asserts the bound by name now. It is
  round 2685's, not an owner audit file.
