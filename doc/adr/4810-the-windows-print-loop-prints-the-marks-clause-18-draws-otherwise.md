# 4810 — The Windows print loop prints the marks clause 18 draws otherwise

Session 2575. Status: **accepted**. ADRs 4747, 4781 to 4783; review 2572 findings 1 to 3.

## Context

Check 3 renders the read-back with the oracle, which follows ISO 32000-2, so it cannot see a
figure ECMA-388 clause 18 draws otherwise; and `printed_check`'s whole-page similarity at 72 dpi
cannot see a dot or a mitre's tip. Findings 1 to 3 are confirmed only by a consumer of clause 18.

## Decision

`rendering-rules.pdf` (`fixtures::rendering_rules`) is printed in CI's `print-windows` loop beside
ADR 4747's fixtures: `72 700 468 0 re f`; `m h S` 12 points wide under each cap; and
`150 300 m 450 300 l 450 500 l 150 500 l 150 300 l h S` 24 points wide, mitred under a limit of 10.
After `printed_check`, `printed_rules` draws the original and the printed PDF at 600 dpi and reads
each mark `tests/support/rule_marks.rs` derives from the standard:

- the rule's column carries at least 72/600 point of ink (§10.7.4 paints the pixels it lies on,
  one pixel at the most a job draws at; clause 18 paints none);
- the butt and the square caps' points are paper within 7 points (§8.5.3.2; clause 18 draws a dot);
- the round cap's point is ink within 2 points (§8.5.3.2's circle);
- at the corner the `h` closes, 10 points out on both axes is ink (§8.4.3.5 mitres the right angle;
  clause 18's implied limit of 1 cuts it 16.97 points along the diagonal), and the opposite corner,
  which both mitre, is the control.

The original is read first, so a mark the oracle does not show is said apart from the print's. On
Linux, `quorra_print.rs` dry-runs the page and reads the same marks on the read-back.

## Consequences

The first Windows run is the reading; until it, findings 1 to 3 are confirmed on the package and
not on paper.
