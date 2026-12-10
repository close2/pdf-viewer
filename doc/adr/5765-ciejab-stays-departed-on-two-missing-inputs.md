# 5765 — CIEJab stays departed, and it now rests on two missing inputs rather than one

Status: **accepted**. ISO 32000-2 §7.4.9 (`JPXDecode`); ITU-T T.801 (= ISO/IEC 15444-2) M.9.2,
Table M.25 and M.11.7.4.2 (`doc/md/T.801.md`); `doc/questions/A348`; ADRs 1383, 2187, 2292, 2793,
2863; `CLAUDE.md` principle 5. §7.4.9 stays `departed`; its note cites this ADR.

## Context

The row departs from the reader's sentence — "PDF processors shall support the JPX baseline set of
enumerated colour spaces" — on enumerated colour space 19, CIEJab, alone, because CIE Publication
131 is unheld and the owner declines to buy it (A348). The departure was re-argued against what the
tree holds now: the colour layer has Lab, ICC, PIMA 7667's e-sRGB and e-sYCC, and the held texts
are ISO/IEC 15444-1 (2000, 2016, 2019), T.801 (08/2002), ICC.1 (1998, 2001, 2022) and ICC.2.

## What the held texts say

- **T.801 Table M.25** defines 19 by reference only: CIEJab "as defined by" CIE Colour Appearance
  Model 97s, CIE Publication 131, with enumerated parameters in the `EP` field.
- **T.801 M.11.7.4.2** (Figure M.21, Table M.31, Equation M-19) is the whole of what the held text
  gives: six 32-bit fields `RJ OJ RA OA RB OB` and their defaults (100 and 0 for J, 255 and
  2^(b−1) for a and b), mapping the codestream's unsigned integers to signed J, a, b. That is a
  decode of the samples into Jab; it is not a colour.
- **No held text defines CIECAM97s.** ISO/IEC 15444-1 names it once, in an informative annex, and
  cites Luo and Hunt's paper in its bibliography; ICC.1:2001 Annex E.1.2 uses only its linearised
  Bradford step; ICC.1-2022 and ISO 32000-2 cite Fairchild's book. None states the inverse model
  that takes J, a, b to XYZ.
- **And the inverse model needs viewing conditions the file cannot state.** CIECAM97s is a
  colour-appearance model: J, a, b are appearance correlates under an adapting luminance, a
  reference white, a background and a surround. M.11.7.4.2's `EP` carries none of them — compare
  M.11.7.4.1's CIELab, whose `EP` names its illuminant — so even with CIE 131 held, the conversion
  of 19 to XYZ would rest on viewing conditions this program chose, not ones the producer stated.

## Decision

Not implemented: it cannot be done properly. The departure stands and its price is now written as
two inputs, not one: (1) the model's definition, CIE 131, unheld by the owner's decision (A348);
(2) the viewing conditions, which T.801 does not let a file state, so that the holder of CIE 131
would still owe a documented choice of conditions (principle 5's "say so plainly, make a deliberate
choice"). 19 keeps §7.4.9's device fallback for its channel count, which
`jpx_enumerated_spaces.rs::a_space_not_drawn_falls_back_to_the_device_space_of_its_channel_count`
holds. The producer's side is unchanged: Issue #29's erratum excludes 19 from conforming image data
(ADR 3581), so a file that states it is not a conforming one.

**What reopens it**: CIE 131 held (a new answer to A348), and a reading of it for reference viewing
conditions the JPX `EP` could rest on. Either alone does not.
