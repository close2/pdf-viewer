# 5810 — A Type 4 program's instruction bound is asked at every instruction, over borrowed tokens

Session 2700. Status: **accepted** and **built**. Context: ISO 32000-2 §7.10.5, §7.2.3, §7.2.4,
CLAUDE.md principle 3; review 2495 finding L05, review 2498's R03.
Code: `crates/pdf-colour/src/function.rs` (`tokens_of`, `compile_postscript`, `push`,
`MAX_INSTRUCTIONS`).
Test: `pdf-colour` `tests/stated_sizes.rs`'s
`a_program_past_the_instruction_bound_holds_no_more_than_the_bound`.

## Decision

1. `push` refuses the program at the first instruction past `MAX_INSTRUCTIONS` (2^16), where the
   count was asked once the whole program was compiled: a mebibyte of `1 ` held 8 MiB of
   instructions before its refusal, and now holds at most the bound's.
2. `tokens_of` replaces `without_comments` and the two whole-text `replace` calls: each line is cut
   at its first PERCENT SIGN (ADR 0361's order is kept: cut before split), split on Table 1's white
   space, and its braces set apart, every token a view of the text.
3. L03's decode bound (ADR 5687, `MAX_PROGRAM_BYTES`) already removed the finding's gibibyte.
