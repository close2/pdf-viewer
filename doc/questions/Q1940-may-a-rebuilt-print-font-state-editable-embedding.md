# Q1940 — May a font `print-job` rebuilds state Editable embedding, whatever the source font allowed?

Source: round 2538, ADR 4551.

## What the tree does now

`print-job` writes each PDF font a job draws as a new CFF OpenType font of its outlines (ADR 4478).
Until this round it stated `fsType` 0x0004, Preview & Print. On Windows, "Microsoft Print To PDF"
then printed no glyph at all: it outlines a Preview & Print font instead of embedding it, and
fails to outline CFF ones (ADR 4551's table, six variants spooled on CI). ECMA-388 \[M2.41]
requires consumers to process every combination, so that is Windows' defect, but the result is a
print with no text, silently.

The round changed the font to 0x0008, Editable embedding: obfuscated (\[M2.46]), "MUST NOT
extract or install permanently" for consumers (\[M2.47]), and embeddable. The printed PDF then
carries the text. The source font's own `fsType`, where it has one, is not consulted.

## The ask

1. **Editable for every rebuilt font** (the tree now). *Recommendation: yes* — the font exists
   only for this job, the job prints what the document already licensed for printing, and the
   alternative loses text.
2. **Or keep the source's restriction where it states Preview & Print**, and draw those runs as
   paths, as Windows does for TrueType: the page prints, and the printed copy has no text.
3. **Or write TrueType outlines** for such fonts, so that Windows' outlining succeeds; this breaks
   ADR 4478's exact crossing (quadratic outlines approximate cubic ones), and the printed copy
   still has no text.

## Meanwhile

Editable is written and checked; nothing waits on this answer.
