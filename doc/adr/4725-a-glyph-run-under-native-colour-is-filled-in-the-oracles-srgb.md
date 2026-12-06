# 4725 — A glyph run under native colour is filled in the oracle's sRGB

Session 2562. Status: **accepted**. ADRs 4618, 4619, 4621, 4627 point 4; ECMA-388 sections 12.1,
15.1 [M8.1] [O8.1], 15.2 [M2.10] [M8.14] [M8.17] [M8.44], 15.1.8 [M8.13] [M8.58]; RFC 0017
section 0.

## Context

Windows CI runs 47613425610 and 47617882761 printed `iccbased-colour.pdf` under `--native-colour`
through "Microsoft Print to PDF": the rectangle's `ContextColor` came back within one level, the
line set in the same profile came back white at every glyph sample, and the printed text layer still
read the line. Text missing from paper is the failure RFC 0017 section 0 names as never acceptable.

The package was written on Linux and read against ECMA-388. The `<Glyphs>` `Fill` is byte for byte
the form the `<Path>` `Fill` takes (`ContextColor ../Metadata/0.icc 1,0.1,0.5,0.2`): section 15.2
lists "The Fill attribute of the <Glyphs> element" among a context colour's places; the schema's
`ST_RscRefColor` is both attributes' type; the profile part is related as a Required Resource
[M2.10] and typed as an ICC profile; the numbers are decimal [M8.14] and match the profile's three
channels [M8.17]; the profile is a version 2 display profile [M8.13] [M8.58]. MuPDF draws the run
green, which is evidence about the reading and no more. **No clause of ECMA-388 is broken by the
package.** The clause the print breaks is the consumer's: [M8.44], "Profiles associated as described
in Table 15–1, and determined to be usable, MUST be used by consumers" — whether in the XPS print
path or in the PDF it hands this tree to read, the CI log cannot say, because no printed PDF was
kept.

## Decision

1. **Under native colour a glyph of a `<Glyphs>` run is filled with the oracle's sRGB**, counted by
   its own reason, `ColourAsSrgb::GlyphRun`, tested after `Composed` and before the profile's
   verdict, so a run never makes a profile part it does not use. sRGB in vector data is the one
   colour every consumer is bound to [M8.1], and the default route prints text in it on the same
   runner. A glyph written as a `<Path>` — a Type 3 glyph of more than one fill (one of one fill
   is a run's, ADR 4570), a glyph no carried font holds — keeps its profile: a path's
   `ContextColor` is the construction the runner printed right.
2. **CI's print loop checks all eight documents before it fails**, naming each that failed, and keeps
   every fixture, its package and the PDF the driver printed as the `print-check` artifact, so the
   next disagreement is read from bytes.

## Consequences

The cost: text in an `ICCBased` colour, or in `DeviceCMYK` under an output intent's profile, is
converted by the oracle rather than by the device's colour management, and black text under a press
profile is the profile's black through sRGB rather than the press's own ink. Fills and strokes keep
native colour. The job's report says how many glyphs were kept back.

Reopened when a printed PDF in the `print-check` artifact shows where the run's colour was lost: if
it is this tree's reading of the driver's PDF, the defect is the renderer's and point 1 is
withdrawn; if a consumer is shown to print a `ContextColor` run, point 1 becomes a choice the job
can make for that consumer.
