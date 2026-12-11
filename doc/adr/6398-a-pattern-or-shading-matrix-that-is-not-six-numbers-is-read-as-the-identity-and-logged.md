# 6398 — A pattern's or a shading's `/Matrix` that is not six numbers is read as the identity, and logged

Session 2774. Status: **accepted**. Context: ISO 32000-2 §8.7.2, §8.7.3.1 Table 74, §8.7.4.1 Table
75, §8.7.4.5.2 Table 78; CLAUDE.md principle 1; ADR 6397; review 2315 finding E03. Code:
`pdf_colour::shading::{matrix_of, MatrixNotSixNumbers}`, `function_based_matrix`;
`pdf_model::content`'s `pattern_matrix`; classes `colour/shading-matrix-malformed`,
`model/pattern-matrix-malformed`. Tests: `shading::tests::
a_function_based_matrix_that_is_not_six_numbers_is_the_identity_and_logged` (`pdf-colour`),
`repair_classes::a_pattern_matrix_that_is_not_six_numbers_is_logged_at_the_content` (`pdf-model`).

## Context

Tables 74, 75 and 78 state `/Matrix` as "An array of six numbers", the identity by default.
`matrix_of` kept the members that were numbers and then asked for six, so `[2 0 0 /X 2 0 0]` read as
`[2 0 0 2 0 0]` — every member after the name one place earlier — and another length read as the
identity; neither was recorded. Failing first: a type 1 shading with that matrix drew at scale 2,
and a tiling pattern with it logged nothing.

## Decision

`matrix_of` reads the entry as written: absent or null (§7.3.9) is the table's default, the
identity, and no repair; present and not an array of exactly six numbers is
`Err(MatrixNotSixNumbers)`. The file then states no matrix, and the caller reads the default and
records the repair: `pdf-model`'s interpreter `model/pattern-matrix-malformed` (§8.7.2, which both
pattern tables cite) at the content that painted with the pattern, said in the page's report as a
form's matrix is; the type 1 shading's reader `colour/shading-matrix-malformed` at the shading's
object, or at the file where the shading is written inside another object. Both map to section 5.1.

The identity rather than the first six numbers: a filtered array is a matrix the file did not
state, and after a dropped member every coefficient stands in another place. The refusal is typed
rather than recorded inside `matrix_of` because the function does not know whose entry it reads or
where the repair belongs, and a `Result` cannot be dropped unseen — a caller that discards it with
`unwrap_or` is a site the census names.

## Consequences

- A pattern or type 1 shading whose `/Matrix` holds a non-number among six numbers now draws at the
  identity, where it drew at the shifted matrix; every other malformed matrix drew at the identity
  already and is now logged.
- A form's `/Matrix` (Table 93) is read by its own reader in `pdf-model`, which takes the first six
  numbers it finds and logs `model/form-matrix-malformed`; it is not changed here.
