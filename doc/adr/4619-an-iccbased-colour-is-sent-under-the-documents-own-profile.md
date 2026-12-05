# 4619 — An `ICCBased` colour is sent under the document's own profile

Session 2548. Status: **accepted**. Under ADR 4618; ISO 32000-2 §8.6.5.5; ECMA-388 sections 15.1.3,
15.1.4, 15.1.8 and 15.2.

## Context

An `ICCBased` space is the one PDF space whose meaning is an ICC profile the document carries
(§8.6.5.5: "based on a cross-platform colour profile as defined by the International Color
Consortium"). Its `/N` is 1, 3 or 4, and Table 15–1 has a `ContextColor` form for each: grayscale,
"RGB with alpha" and CMYK. A device space a §8.6.5.6 default (`/DefaultGray`, `/DefaultRGB`,
`/DefaultCMYK`) redefines as `ICCBased` is that space, and the interpreter retains an `Indexed`
entry over an immediate `ICCBased` base with its profile as it retains a direct selection
(`content::colour::IccSource`).

## Decision

1. **The components and the stream's profile, unchanged**: `ContextColor` with the profile's bytes
   as a part of the package, one part per distinct profile, referenced from every page that uses
   it by a Required Resource relationship [M2.10].
2. **The components as the document's values within Table 68's ranges**, which for `'GRAY'`,
   `'RGB '` and `'CMYK'` are the unit interval section 15.2 clamps to; a profile whose data space
   is `'Lab '` is not sent this way (its a* and b* lie outside the unit interval, ADR 4623).
3. **A profile ADR 4618 point 3 refuses** (class, channels, a version past 4.0) leaves the colour
   in sRGB, said by reason.
4. **Numbers in decimal, never in exponent form** [M8.14], at the precision `markup` already
   writes, which round-trips an `f32`.

## Consequences

The first space built under ADR 4618, because no profile has to be chosen for it: the document
named one. A DeviceCMYK document with a `/DefaultCMYK` reaches the printer as CMYK under this
route, its K-only black included.
