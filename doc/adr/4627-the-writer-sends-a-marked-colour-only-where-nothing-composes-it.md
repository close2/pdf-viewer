# 4627 — The writer sends a marked colour only where nothing composes it, and names it by identity

Session 2549. Status: **accepted**. ADR 4618 points 1, 2 and 5; ECMA-388 sections 2 [S2.30], 15.2
[M2.10] [M8.14], 15.5.

## Context

The interpreter wraps and regroups commands after it pushes them (`pdf_render::provenance`), so a
mark made opaque under `Normal` can end inside a group the list composites at an opacity below one,
or inside an opacity mask. Section 15.5 leaves "non-sRGB alpha and gradient blending" to the
consumer.

## Decision

1. **A mark names its command by the path's `Arc`, the transform's bits and fill or stroke**, and is
   used only where the command's colour is the one the mark says the oracle painted. Two marks
   naming one command with different values are both refused as ambiguous.
2. **Nothing written inside a composing scope is sent**: a group canvas below an opacity of one, or
   an opacity mask's visual. Such a colour stays sRGB, counted `Composed`.
3. **One profile part per distinct profile in the job**, `/Documents/1/Metadata/<n>.icc` (section 2's
   four segments [S2.30]), deduplicated by bytes, related to every page that uses it by a Required
   Resource relationship [M2.10] and referenced from markup by a relative path. Numbers are decimal,
   never in exponent form [M8.14]. A page that becomes one raster forgets the parts it alone made.
4. **Glyph runs take the colour as their `Fill` attribute**: a run continues only over glyphs whose
   `Fill` text is the same, so a run never mixes a `ContextColor` with an sRGB colour.
5. **What a job asked for and did not send is counted** by `ColourAsSrgb`, a marked command the
   writer did not write as markup (inside a region the oracle drew, or behind an empty clip) as
   `NotWritten`.

## Consequences

A transparency group of opaque `ICCBased` marks at an opacity of one still sends them; one below it
does not. The writer's identity rule is the glyph table's (ADR 4422 point 2), so the two side tables
fail the same way: a mark that names nothing costs nothing.
