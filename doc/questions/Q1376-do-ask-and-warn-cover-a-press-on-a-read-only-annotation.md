# Q1376: Do `ask` and `warn` for read-only cover a press on a read-only annotation?

Asked by round 2388 (review `doc/reviews/2388-fix-verification-second-half-audit.md`, finding
`2388-Y13`). This blocks nothing: fix group G1 takes its other findings first.

## The situation

A1156 asked that Table 227's field `ReadOnly` (bit 1) and Table 167's annotation `ReadOnly` (bit 7)
go through `pdf_model::restriction` "with all four reader levels". Round 2360 built
`Operation::ChangeReadOnly`, `on` by default. A fill, a choice or a note's text at `ask` raises a
question, and at `warn` it raises a warning.

The interaction half is different. Hover, press, caret, and a Link's or a widget's own action are
told only whether the level is `on` (`crates/viewer-core/src/viewer.rs`, `reach_read_only`). At
`ask` and at `warn` a press on a read-only annotation therefore goes through with no question and
no warning, exactly as at `off`. ADR 4007's Cost paragraph reads this as deliberate for a widget:
"the fill is the restriction, the press is not". A Link has no fill. Table 167 bit 7 on it says
"do not allow the annotation to interact with the user", and at `ask` nothing is asked.

## The options

1. **A press is asked too.** At `ask`, a press on an annotation that sets the flag raises the
   question before its action runs. At `warn`, it runs and says so. The round's recommendation:
   the four levels then mean the same thing for every act the flag governs.
2. **A press is asked only where no fill follows** (a Link, a non-widget annotation). A widget's
   press stays as ADR 4007 has it, and its fill is asked.
3. **Keep ADR 4007 as it is.** The interaction half has only `on` and not `on`. ADR 4007 then
   records this as the owner's choice.
