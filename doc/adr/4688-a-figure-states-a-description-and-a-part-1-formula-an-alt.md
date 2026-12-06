# 4688 — A Figure states a description, and a part 1 Formula an Alt

Session 2557. Status: **accepted**. ISO 14289-1 sections 7.3 and 7.7; ISO 14289-2 section 8.2.5.28.2.

## Context

Part 1 section 7.3: "Figure tags shall include an alternative representation or replacement text";
section 7.7: mathematical expressions "shall be enclosed within a Formula tag … and shall have an Alt
attribute". Part 2 section 8.2.5.28.2: "A Figure structure element shall have at least one of" `/Alt`
and `/ActualText`; part 2 section 8.2.5.29 replaces part 1's Formula `Alt` with MathML, which is not
read here.

## Decision

`pdfua::content::descriptions` walks the structure tree and, by the type after the role map, reports a
`Figure` with neither `/Alt` nor `/ActualText` in both parts — present is what the clauses ask, and an
empty `/ActualText` is §14.9.4's replacement by nothing, replacement text all the same —, and a `Formula` with no `/Alt`
in part 1 (`Unmet::Undescribed`). Part 1 section 7.3's first sentence — graphics objects tagged
`Figure` — and its "should"-free exceptions ask what a graphic means, which no reading decides.

veraPDF passes a part 1 `Formula` that states `/ActualText` and no `/Alt` (`7.7-t01-pass-b`, `-c`).
Section 7.7's sentence names the `Alt` attribute alone, the errata held under `doc/errata/` correct
nothing in ISO 14289-1, and principle 5 makes veraPDF evidence: the two inputs are refused by this
reading and recorded as a disagreement taken to the clause.
