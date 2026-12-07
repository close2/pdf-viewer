# 4877 — A shaded glyph is painted by its path, beside a run with no `Fill`

Session 2584. Status: **accepted**. Replaces ADR 4746's brush in `<Glyphs.Fill>` and its point 2;
keeps ADR 4840's placement and ADR 4838's one run per line. ADRs 4745, 4747; ECMA-388 sections
12.1, 12.2, 13; ISO 32000-2 §8.7.3.3, §9.2.3.

## Context

Windows CI run 47771875350 printed `pattern-text.pdf` — one line filled with an axial shading
pattern, written as one run whose `<Glyphs.Fill>` held the gradient brush ADR 4840 places right —
through Microsoft Print to PDF as `printed text: "Underitsownprofile"` and `ink: 0 of the
original's 1389 inked pixels`. The XPS print path kept the run's text and painted none of its
brush, as it kept the text and dropped the paint of a run in `ContextColor` (ADR 4745's probe, which
read rendering mode 3 and no fill). mupdf draws the same package's ramp, and ECMA-388 section 12.2
lets a run take "Any brush", so the markup is conforming and the consumer is the limit. The cause is
read from the driver's own output, so no probe was added.

The same driver prints a gradient brush on a `<Path>`: CI's `triangle-mesh`, `patch-mesh` and
`gouraud-triangle` pages are paths filled with linear gradient brushes, and the same run printed
each within check 3's Windows half (mean errors 0.23, 0.14 and 0.23 levels).

## Decision

1. **A glyph fill painted with a shading is written as the `<Path>` the classification admits
   it as**, the brush a path takes (ADRs 4509, 4702, 4703, 4840), in the glyph's own space under its
   own `RenderTransform`. Each glyph is its own path, so overlapping glyphs under an `Opacity` below
   one compose twice where they overlap, as §9.2.3 paints each glyph, and no union's winding is
   assumed.
2. **The glyph still joins a run, and the run has no `Fill`.** Section 12.1: "If the Fill property
   is not specified, the <Glyphs> element has no visible effect", and the element "supports search
   and selection features in viewing consumers". The run states the text and the glyph positions
   alone, so the page keeps its text layer and paints each glyph once. A run with no `Fill` carries
   no brush, so the glyphs of a line join one run whatever their patterns' placement; ADR 4746
   point 2's byte comparison of brushes is gone with the brush.
3. **The reader reads a run with no `Fill` as text and no fill**, and refuses a run with
   `<Glyphs.Fill>`, which the writer no longer writes. Check 3's read-back draws the paths.
4. **CI reads it**: `printed_check` with `pattern-text`'s line asks for the text and for half the
   original's inked pixels (ADR 4840's check), unchanged.

## Consequences

The package grows by one brush per shaded glyph, as it was before ADR 4746. If a Windows run reads
the ink but not the line, the driver drops a run with no `Fill` from its text layer; the next
construction is then the run kept with a fill that paints nothing a consumer can see, chosen against
that reading, and the line check says which happened.
