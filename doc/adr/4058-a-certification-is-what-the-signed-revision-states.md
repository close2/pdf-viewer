# 4058 — A certification is what the signed revision states

Session 2405, a fix round. Status: **implemented**. Context: review 2387 Y02 (review 2319 G01);
ADR 3937 (the word binds what was signed and what was permitted after it); ISO 32000-2 §12.8.1,
§12.8.2.2.1, §12.8.2.2.2 Table 257, §12.8.6 Table 263.

## Context

`viewer_core::notes` took §12.8.2.2's level from `signature::permissions`, which reads `/Perms`
from the *current* catalog. An incremental update that wrote a catalog without `/Perms`, or
restated the signature dictionary at a looser `/P`, made the certification absent or weaker; the
changes after it were then only counted, and the word *valid* was said.

## Decision

The level a comparison ranks against is read from the revision the signature signed
(`revision::Comparison::signed_revision`), by `signature::certification`: the `/P` of the
`DocMDP` transform in the signature dictionary's own `/Reference`, found as the value of a signed
field or through that revision's `/Perms /DocMDP`. §12.8.2.2.2 is the reason — the signed range
"is known to correspond to the state of the document at the time of signing" — and §12.8.1 is
why the signature's own transform, not `/Perms`, is what makes it a certification: `/Perms`
adds prevention. Where the two states cannot be compared, the current file's reading of the
signature's transform is used, and the comparison's refusal already withholds the word.

What a later revision changed is said beside the ranking: `/Perms` no longer naming the signature,
a different level, no transform at all, or a transform stated only after signing. The last is
still ranked against — a restriction written later restricts nobody who did not sign it, and
ranking against it is the stricter reading (ADR 3937's existing test keeps that case).

## Consequences

A signature that states a `DocMDP` transform and is not named by `/Perms` is now ranked as a
certification, as §12.8.1 makes it one. §12.8.2.3's `/UR3` rights are still read from the
current permissions dictionary; an update that drops `/UR3` removes that signature from the
report, which is the next hole of the same kind.
