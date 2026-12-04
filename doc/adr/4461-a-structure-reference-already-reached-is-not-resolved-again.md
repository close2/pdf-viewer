# 4461 — A structure reference already reached is not resolved again

Session 2524. Status: **accepted**. Context: review 2497's D02, ISO 32000-2 §14.7.2 ("the
structure hierarchy" is a tree), ADR 4395.

**The decision.** `Tree::bounded_children` passes over, unresolved, a reference its own `/K` has
already named and — from `Tree::walk` — one the walk has already entered. `viewer-core`'s
accessibility walk tests the set of elements it reached and does not enter one twice, as its
`withhold` already did.

**Why.** A child was resolved into an owned dictionary before anything asked whether it had been
reached, so a `/K` naming one element 65 536 times copied it 65 536 times in one call, and a second
level made it 2^32. In a tree no object is a child twice, so an element named again is the same
element and reading it once loses nothing the clause defines; `Tree::walk`'s comment already
promised "visiting each element once".

**Costs.** A set of references a `/K` array. A file listing one element under two parents shows it
once, under the first.
