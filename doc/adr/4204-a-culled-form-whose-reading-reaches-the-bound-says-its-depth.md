# 4204 — A culled form whose reading reaches the bound says its depth

Session 2442. Status: **accepted and built**. Amends ADR 4076 and extends ADR 4167's `Bound` to it.
Agrees with ADR 4104's first bullet and with ADR 0793's report. Code: `pdf-model`'s
`content/markless.rs` (`Interpreter::culled_reading`, `Interpreter::reading_once`, `SaidKey`'s
question) and `content/xobject.rs`'s form `Do`. Tests: `tests/hostile_budgets.rs`
(`a_fan_out_that_paints_behind_a_disjoint_clip_and_reaches_the_bound_says_its_depth`, and as
controls `a_fan_out_that_paints_behind_a_disjoint_clip_is_not_entered` and
`a_form_whose_box_touches_the_clip_is_entered`).

## Context

ADR 4076 leaves a form unread where §8.10.1's clip to its `/BBox` and the clip in force do not meet,
and every effect of the form is a mark. The scan answered that question from the form's bytes
alone. But a reading of a form whose chain below reaches `MAX_FORM_DEPTH` leaves something besides
marks: `Interpreter::run` refuses the stream at the bound with `LimitReached { limit:
"MAX_FORM_DEPTH" }`, or names the cycle (ADR 0793, ADR 1411). A sixty-five-level fan-out painting
behind a disjoint clip therefore reported nothing on main. The same fan-out unclipped, or one that
marks nothing, reports the depth.

## Decision

Three ADRs bear on this, and they agree once each is read for its own question:

- ADR 4076's question is whether everything a form leaves is a mark its box confines.
- ADR 0793's refusal at the bound is a report, and a report is not a mark.
- ADR 4104 holds that a report depending on where the form is invoked stays with the reading.

So a culled form whose reading reaches the bound does not leave only marks at that depth, and the
report is right. It is read, but not at every path: ADR 4167's argument carries over unchanged.
Every form a culled form invokes is invoked under the same empty clip, because §8.5.4 makes a clip
an intersection. So the refusal is all that such a reading leaves that depends on the invocation,
and it depends only on the depth and on which of the chain's streams the form reaches.
`culled_reading` therefore reads it once per label and per `Bound`. The key carries the question
(`SaidKey`), so a form read under the marks-only answer is never taken for one read under the
markless answer. A culled form whose reading stays inside the bound is unread, as before.

## Cost

Nothing for a culled form above a shallow chain. One reading per depth for a culled chain that
reaches the bound, which the hundred-level test reads in milliseconds.
