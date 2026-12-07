# 4865 — A part 1 `Figure`'s empty `/Alt` represents nothing

Session 2582. Status: **accepted**. ISO 14289-1 section 7.3; ISO 14289-2 section 8.2.5.28.2; ISO
32000-2 §14.9.3, §14.9.4; ADR 4688, which this amends for part 1's `/Alt`.

## Context

ADR 4688 read part 1 section 7.3 as asking that `/Alt` or `/ActualText` be present, quoting the
sentence to "replacement text". The sentence goes on: "Figure tags shall include an alternative
representation or replacement text that represents the contents marked with the Figure tag". veraPDF
fails 7.3-t01-fail-b, a `Figure` with `/Alt ()`.

## Decision

Under part 1, an `/Alt` whose text is empty (after decoding, so `<FEFF>` too) is no alternative
representation of anything, and a `Figure` with no other is `Unmet::Undescribed`. An empty
`/ActualText` stays accepted as ADR 4688 argued: §14.9.4's replacement text stands for the
content's characters, and none is a value. Part 2 section 8.2.5.28.2 asks for "an alternate
description (Alt property)" without part 1's qualifier, and is read as presence, as veraPDF reads
it. Part 1 section 7.7's `Formula` "shall have an Alt attribute" names the attribute alone and stays
presence (7.7-t01-fail-b stays, ADR 4866).

## Consequences

7.3-t01-fail-b leaves the list.
