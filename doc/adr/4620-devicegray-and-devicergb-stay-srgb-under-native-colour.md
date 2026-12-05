# 4620 — `DeviceGray` and `DeviceRGB` stay sRGB under native colour

Session 2548. Status: **accepted**. Under ADR 4618; ISO 32000-2 §8.6.4.2, §8.6.4.3; ECMA-388
sections 15.1.1 and 15.1.3.

## Context

Section 15.1.3: "Gray colors for vector elements can be specified as sRGB or scRGB colors with the
red, blue and green components set to the same value." With no §8.6.5.6 default and no §14.11.5
output intent, the oracle's colour for `rg` is its three operands and for `g` its one operand in
each channel (§10.4.2.2), and ADR 4426's eight-bit form already states that value.

## Decision

1. **The sRGB form ADR 4426 writes**, under `--native-colour` as without it. A `ContextColor`
   would need a profile, and the document names none: writing one for these spaces would be this
   tree's choice of what the device space means, where the sRGB form is the consumer's own
   [M8.46], [M8.47].
2. **A device space the document redefines is not this space.** Under a `/DefaultGray` or
   `/DefaultRGB` it is `ICCBased` (ADR 4619); under an RGB or grey output intent the document's
   `/DestOutputProfile` is its meaning, and it takes ADR 4621's route for an intent's profile.

## Consequences

No mark is pushed for either space, so the side table stays small on the common page.
