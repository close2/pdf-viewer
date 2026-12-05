# 4623 — CIE-based spaces stay sRGB, and an `Indexed` entry takes its base's route

Session 2548. Status: **accepted**. Under ADR 4618; ISO 32000-2 §8.6.5.2 to §8.6.5.4, §8.6.6.3;
ECMA-388 sections 15.1.8 and 15.2.

## Context

`CalGray`, `CalRGB` and `Lab` carry parameters, not a profile: a white point, a gamma or a matrix,
and for `Lab` the `/Range` of a* and b*. ECMA-388 accepts a colour space conversion profile
[M8.13], but section 15.2 clamps every channel float "to the valid range from 0.0 to 1.0 before
further processing" and scales it to the profile's 8- or 16-bit input [M8.31]. An `Indexed`
entry is a colour of its base space looked up in a table (§8.6.6.3).

## Decision

1. **`CalGray`, `CalRGB` and `Lab` stay sRGB**, the oracle's conversion. A profile for each would
   be built by this tree from the parameters: for `CalGray` and `CalRGB` an exact one is
   constructible (a gamma per channel and a matrix to XYZ is the ICC matrix-and-curve model), and
   is the construction to take if a corpus document needs it; for `Lab`, the clamp to the unit
   interval means a* and b* travel only under an encoding the profile itself defines, so the
   values written would no longer be the document's. Recorded as a choice, reopened by either.
2. **An `Indexed` entry is its base's colour**: over an immediate `ICCBased` base it is ADR 4619's
   route with the looked-up components, over `DeviceCMYK` ADR 4621's, and over any other base the
   base's own ADR here.

## Consequences

No profile is authored by this tree under `--native-colour`: every profile sent is one the
document carries.
