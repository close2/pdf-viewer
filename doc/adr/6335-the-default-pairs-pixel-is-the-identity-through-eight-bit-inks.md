# 6335 — RGB through a DeviceCMYK group comes back as the identity, less eight-bit inks

Session 2766. Status: **accepted**. Context: CLAUDE.md principle 5; ISO 32000-2 §10.4.2.1,
§11.4.7, §11.7.2; ADRs 0251, 0263; review 2311 finding T03. Tests: `pdf-model` `colour_suite`
`pattern_tint_context::the_default_pair_is_the_identity_through_eight_bit_inks` and the four
assertions that use its `DEFAULT_PAIR`.

## Context

Four tests asserted `[51, 102, 154]` for `0.2 0.4 0.6` painted into a `DeviceCMYK` page group with
no black-generation pair stated, and nothing derived the 154. With no pair stated, the colour goes
into the group through the right inverse of the press's ink cube and comes out through the cube
(ADR 0263, `ColourSpace::to_cmyk`), so the exact round trip is the identity, `(51, 102, 153)`.
Measured: the separation is `(0.774, 0.346, 0.021, 0.288)`, and its image is
`(51.000, 102.005, 152.998)` of 255. The group is composited in two premultiplied eight-bit rasters,
each ink held as its additive complement (ADR 0251), a price `pdf_render::blending::resolve` states
as at most one level of 255. Held in bytes, those inks come back as `(51.41, 102.38, 153.53)`, so
the blue is 154. Neither the search nor a rounding step is at fault, and 153 would be wrong for
this pipeline.

## Decision

The expected pixel is derived, not captured: one test computes it through the public conversions,
the separation, its image, the eight-bit hold and the cube, and checks first that the separation
reproduces the colour. The four pixel assertions use that derived constant.

## Consequences

A change to the press, the separation or the precision of the group rasters moves the derivation
and the pixels together, and a change to which pair is in force moves only the pixels.
