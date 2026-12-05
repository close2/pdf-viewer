# 4551 — A rebuilt font states Editable embedding

Session 2538. Status: **accepted**. Supersedes ADR 4478 point 5 (Preview & Print); Q1940 asks
the owner whether it stands.

## Context

With the package accepted (ADR 4549), "Microsoft Print To PDF" printed both fixtures with every
path and no glyph: in the printed PDF each `<Glyphs>` became a `q … cm … rg Q` with nothing
between, no font resource, no text (CI run 47491823818). Six variants of the written package,
differing only in the font, were spooled as they stood (`PrintQueue.AddJob`, runs 47492752094 and
47492936181):

| font | `fsType` | Restricted Font relationship | printed |
|---|---|---|---|
| CFF, as written | 0x0004 Preview & Print | yes | no glyphs |
| CFF | 0x0004 | no | no glyphs |
| TrueType (the same outlines, quadratic) | 0x0004 | yes | glyphs as paths, no text |
| CFF | 0x0000 Installable | no | `Type0` font with `ToUnicode`, text |
| CFF | 0x0008 Editable | no | `Type0` font with `ToUnicode`, text |
| CFF, not obfuscated | 0x0000 | no | text |

WPF loads the font, OTS and fontTools accept it. Windows' converter outlines a Preview & Print
font rather than embed it in the PDF, and fails to outline CFF ones. ECMA-388 section 9.1.7.2
says consumers "MUST be able to process OpenXPS Documents using any combination of these
embedding and obfuscation mechanisms" (\[M2.41]), so Windows breaks the clause; the package did
not. But a print that silently loses every character is the one result a print job may not have,
and the consumer is the one the job prints through.

## Decision

1. **`fsType` is 0x0008, Editable embedding** (`font::FS_TYPE`). Table 9–7 then requires
   obfuscation (\[M2.46], kept) and no Restricted Font relationship, which is no longer written.
   Of the two settings that print, Editable is the narrower: like Preview & Print it may be
   embedded and only temporarily loaded, and a consumer "MUST NOT extract or install permanently"
   (\[M2.47]); Installable would claim more for a font built from a document's outlines.
2. **The reader refuses a font whose `fsType` is anything else**, so check 3's read-back half
   sees the class Windows drops.
3. **Q1940 asks the owner** whether Editable stands, given that the source font's own rights may
   be Preview & Print; the alternative it offers is to keep Preview & Print where the source says
   so and draw those runs as paths (`GlyphAsPath`), losing the printed copy's text.

## Consequences

The printed PDF carries the job's text (with a `ToUnicode` the converter writes), which is what
`printed_check` asks. The rights a source font states are not carried into the rebuilt font;
until Q1940 is answered, that is the cost written down here.
