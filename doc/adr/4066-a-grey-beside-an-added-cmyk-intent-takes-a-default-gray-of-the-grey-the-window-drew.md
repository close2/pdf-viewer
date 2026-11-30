# 4066 — A grey beside an added CMYK intent takes a `/DefaultGray` of the grey the window drew

Session 2407, an archive round. Status: **implemented** (`pdf-colour`: `colour/grey_profile.rs`,
`data/icc/quorra-srgb-grey.icc`; `pdf-transform`: `archive/default_gray.rs`, `Rewrite::DefaultGray`,
`Answer::GreyUnderAnyIntent`). Context: review 2390 Q02; ADRs 2708, 2712, 2713, 2765.
Clauses: ISO 19005-2 and ISO 19005-4 section 6.2.4.3; ISO 32000-2 §8.6.5.6, §10.4.2.2, §11.5.3.

## Context

Under a CMYK output intent section 6.2.4.3 has a conforming reader draw `DeviceGray` as the press's
black ink alone, and this renderer does (ADR 2712). A conversion that adds such an intent moved
`0 g` from (0, 0, 0) to the inks' (28, 27, 26) and said so only in words. ADR 2712 recorded that
"the converter writes no /DefaultGray"; the subclause's first licence is exactly that default, and
§8.6.5.6 lets it outrank the grey rule (ADR 2765).

## Decision

- `pdf-colour` writes a monochrome display profile (ICC v2.2, `mntr`/`GRAY`, `desc`, `cprt`, `wtpt`
  D50, `kTRC` = IEC 61966-2-1's decoding at 4096 points), checked in and compared by a test; a grey
  drawn through it is the device grey within half a level.
- Where the intent is a CMYK one this conversion adds (any press: inks, shipped, configured,
  supplied) and the file paints `DeviceGray`, the grey rows are answered by an `ICCBased`
  `/DefaultGray` over that profile, written at the same sites as the other defaults, as a statement.
- **Withheld where grey may composite in four components** — a grey painted under a CMYK blending
  space, or any file with a CMYK group `CS` (a soft mask's group among them, which the survey's
  blending record does not reach): there the source drew the grey as black ink too, and a default
  would separate it through the profile and move the mask (ADR 2708). The grey row then carries
  `GREY_AS_THE_PRESS_BLACK`, which says the greys move.

## Not settled

The withheld case is a moved grey stated in words, not a loss a profile can refuse; making it one,
or narrowing the condition to grey actually inside a CMYK group, is later work.
