# 6103 — A rollover or down appearance that is the normal one again is removed at no cost

Session 2737. Status: **accepted**, built. Context: ISO 19005-2 and ISO 19005-4 section 6.3.3; ISO
32000-2 §12.5.5 and Table 170; ADR 1234; round record 2728's ranking.

## Context

`annotations/appearance-dictionary-holds-only-normal` stops 22 sources by itself. Its answer
removes every key but `/N` from the appearance dictionary and is the loss `appearance-states`: the
producer's artwork for the rollover and down states leaves the file (ADR 1234). The round was asked
whether any of the 22 loses nothing.

## The census

20 hold widgets whose `/D` subdictionaries draw states differently from `/N`'s. The Isartor stamp's
`/R` and `/D` differ from its `/N`. The two veraPDF fixtures `6-3-3-t02-fail-a` (part 2 and part 4)
hold a circle whose `/D` is a second object with `/N`'s dictionary and bytes, byte for byte.

## Decision

Table 170 gives `/R` and `/D` the default "the value of the N entry". So once one is removed, a
reader draws `/N` in that state. Where the removed value already is `/N`, the reader draws what it
drew before. `prepare::ExtraAppearanceStates::only_the_normal_again` holds where every removed
entry is one of these:

- the same object as `/N`;
- a stream equal to `/N`'s in dictionary and raw bytes;
- a subdictionary naming exactly `/N`'s states, each so equal.

Where it holds, `met_by_the_normal_again` makes the row `Mechanical(ExtraAppearanceStatesRemoved)`.
Equality is of the bytes as written. Two streams that decode alike but are encoded differently are
not compared, and they keep the loss: deciding them equal would need a decode this step does not
otherwise do.

The existing test `a_rollover_appearance_goes_only_with_authorisation` named `/N`'s own object as
`/R` and `/D`, which under this reading loses nothing. Its fixture now draws different artwork in
those states, so it still tests the loss it was written for.

## Consequences

Two sources moved, at 2b, 2u, 4 and 4e each. Our read-back and veraPDF pass every output.
`doc/pdf-a-conversion-limits.md` section 4.4 names the case.
