# 4624 — Gradients and images stay sRGB under native colour

Session 2548. Status: **accepted**. Under ADR 4618; ECMA-388 sections 15.3.7 and 15.5; ADRs 4424,
4426 point 2, 4493.

## Context

ADR 4618 names solid fills, strokes and glyph fills. A gradient's stops are colours too, and
section 15.5 decides their blending: "the specified blending color space is used only if no
gradient stop color values are specified using sRGB or scRGB colors", and otherwise "the color
interpolation mode of the gradient brush MUST be used" [M8.25] — a blending space this tree's
PrintTicket does not state. An image's colours are its PNG samples (ADR 4426 point 2), or a
passed-through JPEG's (ADR 4493), and section 15.3.7 orders the profile an image part may carry.

## Decision

1. **A shading's stops and a mesh's triangles stay sRGB**: an interpolation the oracle performed
   in its own space would be repeated by the consumer in one this tree does not choose, and
   section 15.5 calls non-sRGB blending "implementation-specific".
2. **Images stay ADR 4426's PNG** (or ADR 4493's JPEG), with no associated profile. An image in an
   `ICCBased` space sent with its profile under section 15.3.7's precedence is a construction of
   its own, with the PNG `iCCP` chunk and the JPEG `APP2` marker each a route to price, and ADR
   4493's rule that a passed-through codestream carries no `APP2` to be reread first.

## Consequences

`--native-colour` changes vector solid colour alone; the job's report says so beside the option.
