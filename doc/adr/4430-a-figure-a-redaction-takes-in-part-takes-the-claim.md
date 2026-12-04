# 4430 — A Figure a redaction takes in part keeps no description, and the output claims no PDF/UA

Session 2520. Status: **accepted**, built. Context: `doc/questions/A1767` (option 1, the owner's),
review 2505's P08, `doc/todo/81`; ISO 14289-1 sections 7.3 and 7.7; ISO 14289-2 section
8.2.5.28.2; ADR 3725, ADR 4346 (the one place a writer settles the claim), ADR 4429.

## Decision

A `Figure` or `Formula` — its `/S`, or the standard type the root's `/RoleMap` maps it to — whose
content the removal reached and did not take whole loses its `/Alt` and `/ActualText` with the rest
of ADR 3725's describing entries, because they described the removed part too (A834: nothing of
what is removed may leak). Part 1 section 7.3 says "Figure tags shall include an alternative
representation or replacement text" and section 7.7 that a Formula "shall have an Alt attribute";
a description of what is left would be text this program composes, which is on the far side of
the authoring line. So the redaction settles the claim as `Unshown::FigureUndescribed`, the
identification is cut from the packet, and the report names the loss with those clauses.

The same holds for an ancestor `Figure` that loses its description because an element below it
was reached, and for a new element written for a form's copies that is a `Figure`. A `Figure`
taken whole is pruned (ADR 4429) and costs nothing.
