# 4622 — `Separation` and `DeviceN` stay the alternate the oracle drew

Session 2548. Status: **accepted**. Under ADR 4618; ISO 32000-2 §8.6.6.4, §8.6.6.5; ECMA-388
sections 15.1.5, 15.1.6, 15.1.8 and 15.2.5–15.2.6.

## Context

Section 15.1.6: named colours, and section 15.1.5: N-channel colours, are each "supported through
the use of color management transformations from an ICC profile"; Table 15–1's named form is
`ContextColor ProfileURI AlphaFloat, TintFloat`, and "[t]he set of usable Named Color profiles is
limited to 1-, 2-, 3-, 4-, 5-, 6-, 7-, or 8-colors" (section 15.1.8). A PDF `Separation` or
`DeviceN` space carries no ICC profile: it carries colourant names, an alternate space and a tint
transform function (§8.6.6.4, §8.6.6.5), and a `/Colorants` or `/Process` attribute where present.

## Decision

1. **The alternate the oracle drew, in sRGB, as ADR 4426 writes it**, under `--native-colour` as
   without it.
2. **Why not a constructed profile.** The only profile that could carry the name is one this tree
   would build — a named colour profile from the colourant's name and the alternate's value at full
   tint, or an N-component lookup table sampled from the tint transform. ECMA-388 states the
   syntax's tint and nothing of how a consumer applies a tint to a named colour, so the meaning of
   such a part on a given printer is not one the producer can derive; and the plate a spot colour
   names is not sent either way (RFC 0017 section 3.5's table). Recorded as a choice where the
   specification is silent, and reopened by an Ecma erratum or a later edition that states the
   tint's application.
3. **A `DeviceN` whose components are exactly the four process colourants** of a `/Process`
   dictionary whose `/ColorSpace` is `DeviceCMYK` (§8.6.6.5, Table 71's `/Components`), each
   named once, states CMYK values in another order; reordered, it takes ADR 4621's route. A
   `DeviceN` with any other component, or fewer, stays as point 1.

## Consequences

A spot colour prints as the screen showed it. Point 3 lets a process-only `DeviceN` reach a
CMYK printer as CMYK where the document states the profile.
