# 4618 — Native colour is a mark's own values under a profile, where the oracle converted nothing else

Session 2548. Status: **accepted**. The owner's A1835 point 1 ("sRGB by default ... with
`--native-colour` as an opt-in option later (each colour space its own ADR)"); amends ADR 4426
point 1 for a job that asks. ADRs 4619 to 4624 decide each space under this one.

## Context

ADR 4426 writes every colour as the oracle's 8-bit sRGB. ECMA-388 (first edition) section 15.2's
`ContextColor ProfileURI AlphaFloat, Chan0Float, ...` states a colour as channel values under an
ICC profile part, which "MUST be added as a Required Resource relationship to the FixedPage part
[M2.10]"; for any space but sRGB and scRGB "OpenXPS producers MUST provide color management using
associated or embedded ... ICC profiles" [M8.12], and "Profiles associated as described in Table
15–1, and determined to be usable, MUST be used by consumers [M8.44]". The display list carries no
colour space (`pdf_render::Color`'s own comment): the oracle converted every colour before the list
was built, so a document's values reach no spool today.

## Decision

1. **Carried beside the list, as the glyphs are.** A print interpretation pushes, for each solid
   fill, stroke and glyph fill it paints under the conditions of point 2, a mark naming the command
   by identity (the outline's `Arc` and the transform, ADR 4422 point 2's rule), the colour the
   oracle painted, and the source: the components and the profile's bytes. It crosses the confined
   protocol and `PrintPage` as `glyphs` and `images` do; a fill no mark names stays sRGB.
2. **Only where nothing but the profile's own transform stands between the values and the page.**
   The mark is opaque (alpha 1) under `Normal` with no soft mask and no group of its own blending
   space, because section 15.5 makes "non-sRGB alpha and gradient blending ... implementation-
   specific" and allows a consumer "conversion to the simpler sRGB color space, resulting in
   deviations"; no §10.5 transfer function and no §8.6.7 overprint is in force, each of which the
   oracle applies to the converted colour; and the rendering intent is `RelativeColorimetric`,
   because XPS states no intent per element and Table 15–4 recommends Relative Colorimetric for
   every vector colour type — a mark under another intent would print under one it did not ask for.
3. **The profile is checked before it is sent** ([M8.13], [M8.58]): its class is input, output,
   display (RGB only), colour space conversion or named colour; its channel count is the space's;
   and its version is 2.x or 4.0, the older specification "when consumer support of the newer ISO
   version cannot be ascertained" — a print job cannot ascertain it. Anything else is sRGB, and
   the job's report says which space and why.
4. **Check 3 reads `ContextColor` back** through `pdf-colour`'s own transform under relative
   colorimetry, so the read-back is still compared with the oracle's pixels, under the bound
   `check::LEVEL_BOUND` derives plus the profile's own rounding, which the ADR that builds it prices.
5. **Off by default**: `--native-colour` in `quorra-print`, a setter in `print_windows::job` and in
   `quorra_print_*`. A job that takes it says so in its report, and each mark left in sRGB is
   counted by reason, as `UnmarkedGlyphs` counts glyphs.

## Consequences

The pipeline crosses `pdf-model`, `pdf-render`, `viewer-confined`, `viewer-core`, `print-job`,
`print-windows` and `viewer-ffi`; it is built ICCBased first (ADR 4619), the one space whose
profile is the document's own. A page printed this way is the printer's colour management of the
document's values, and no longer equal to the screen's — the price A1835 accepted for an opt-in.
