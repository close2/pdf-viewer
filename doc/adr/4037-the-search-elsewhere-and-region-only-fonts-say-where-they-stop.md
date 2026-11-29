# 4037 — The search elsewhere reads every chain, and a region-only font it cannot strip is named

Session 2399. Status: **accepted**. Context: review 2387 findings Y14 and Y15; ADR 3962;
ADR 3964; ISO 32000-2 §12.3.3, §12.5.6.23.

## The search for copies elsewhere (Y15)

The breadth-first search for the removed words outside the region stopped silently at 64
references from the catalog or at a 512-character path. An outline is a `/Next` chain as long as
the document has items, so a title past about the thirtieth from either end was never read. The
depth now counts only the nesting of direct objects inside one object and starts again at each
reference; the seen set ends the walk, since each object enters the queue once. The path that
names a place keeps its last 512 bytes after an ellipsis, and whether it passed a key that draws a
page is carried beside it rather than read back out of the text. A value past 64 nested direct
objects — which the parser does not produce — is named as not read rather than passed over.

## Fonts only the region used (Y14)

ADR 3962 writes a font only the region used without its program, `/ToUnicode` and
`/Differences` where the page's own `/Resources /Font` holds it and nothing else refers to it. A
font held anywhere else — a form's resources, a dictionary inherited from `/Pages`, a
`/Resources` object several pages share — or a Type 3 font may be drawn by content this page's
walk never read, so stripping it from this page's evidence alone could damage another page. Such
a font is now **named in a warning** on the page, so the report never passes it as clean.
Extending the stripping itself needs a document-wide proof that nothing else draws the font, the
search `undrawn` makes for forms and images; that is the follow-up, not this decision.
