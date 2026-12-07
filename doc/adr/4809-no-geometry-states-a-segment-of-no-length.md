# 4809 — No geometry states a segment of no length

Session 2575. Status: **accepted**. ADR 4783; review 2572 finding 10.

## Context

Section 11.2.2.1: "Line segments and curve segments SHOULD NOT be specified as zero-length \[S4.1].
If they are specified as zero-length, they are not drawn." ADR 4783 met it for strokes, where a
zero-length segment cuts a mitre (section 18.6.7.3); fills and clips still carried a repeated
point, or the line back to a figure's start before its `Z`, as the list had them.

## Decision

`markup::path_data`, which writes every geometry the package holds, writes it without them
(`figures::without_zero_length`): a segment that begins where it ends, and a line back to the
start that a `Z` follows, which the `Z` draws. A segment of no length bounds no area, and the line
back is the one §8.5.3.1 closes an open subpath with before filling, so no fill or clip changes.

## Consequences

Test: `rendering_rules.rs` `a_fill_and_a_clip_state_no_segment_of_no_length` (failed first: two in
the fill).
