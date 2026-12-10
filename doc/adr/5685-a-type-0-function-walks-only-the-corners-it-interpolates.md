# 5685 — A type 0 function walks only the corners it interpolates, and interpolates along at most sixteen inputs

Session 2685. Status: **accepted** and **built**. Context: ISO 32000-2 §7.10.2 and Table 39, ICC.1:2022
§10.12.3 (`lutAToBType`'s CLUT), CLAUDE.md principle 3; review 2495 finding L01.
Code: `crates/pdf-colour/src/function.rs` (`Sampled::eval_into`, `MAX_INTERPOLATED_INPUTS`,
`interpolates_within_bound`). Tests: `pdf-model` `tests/hostile_functions.rs`'s
`forty_inputs_of_one_sample_each_are_evaluated_at_one_corner` and
`more_interpolated_inputs_than_the_bound_are_refused_by_name`.

## Context

Multilinear interpolation of m inputs reads the 2^m samples at the corners of a cell. The evaluator
walked all 2^m, and its comment said m was bounded by the sample limit (2^22). That holds only for
inputs of `/Size` 2 or more: Table 39 makes `/Size` "an array of m positive integers", so 1 is valid,
adds no sample, and the only bound left on m was `MAX_VALUES` (64). Forty inputs of size 1 passed
every check and cost 2^40 × 40 steps an evaluation, on the first fill of a forty-colourant `DeviceN`.

## Decision

1. **The walk visits only the inputs whose fraction is not zero.** An input of size 1, or one exactly
   on a sample, gives its upper corner a weight of zero. The corners that remain are visited in the
   order the whole walk visited them, and each weight is the same product without its factors of
   one, so the answer is the same bits.
2. **A function interpolating along more than `MAX_INTERPOLATED_INPUTS` (16) inputs, those of size 2
   or more, is refused by name.** This is a choice; the standard bounds m nowhere. Sixteen is the most
   input channels the ICC's own colour lookup table can state (its grid-point field has sixteen
   entries, "only the first i entries are used"), the widest such table any colour standard writes.
   The sample bound alone would have allowed 22.

## Consequences

- An evaluation costs at most 2^16 corners. That is still a cost per cell, which ADR 5688 prices.
- A function of 17 to 22 interpolated inputs, which no known producer writes, is refused and its
  caller falls back as for any unusable function, reported. Reopened by a file that carries one.
