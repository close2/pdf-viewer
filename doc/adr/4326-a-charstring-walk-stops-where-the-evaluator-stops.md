# 4326 — A charstring walk stops where the evaluator stops: its stack, and a `seac` inside a `seac`

Session 2502. Status: **accepted**. Context: review 2492 findings U01 and U12, ADR 2572
(`CHARSTRING_OPERATIONS`), ADR 4027 (the Type 1 defect walk).

**U01.** The Type 1 defect walk followed a `seac`'s components with no depth bound, so glyph `A`
as `0 0 0 65 65 seac` followed itself until the stack overflowed, on the page-one path. The Type 1
Font Format's `seac` composes two characters into an accented one, and `read-fonts`' evaluator
refuses a `seac` inside a component (`in_seac`). The walk does the same: a nested `seac` stops it,
and the glyph is then refused by the evaluator as before, by name (`outline_refusal`).

**U12.** Four walks of this crate held as many operands as `CHARSTRING_OPERATIONS` allows, a
million and eight megabytes. They now stop at `EVALUATOR_STACK`, 513, which is the evaluator's own
`MAX_STACK`, so a glyph a walk gives up on is a glyph the evaluator gives up on too. That is the
agreement ADR 2572 keeps for the operation count, and not the formats' 48 or 24, which the
evaluator does not enforce. Each walk stops with the answer it already gives when its budget runs
out:

- `embed::reach`: `Unfollowable`, so every subroutine is kept;
- `LocalSubrWalk`: counted as a call;
- `BodyWalk`: `None`;
- the Type 1 defect walk: `Stop`.
