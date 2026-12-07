# Q2096 — Should a save embed the shipped face for a filled field's unembedded `/DA` font?

Asked by round 2598 (ADR 4989). Nothing is blocked: the tree removes the PDF/UA claim by name until
an answer says otherwise.

## The situation

A person fills a field of a document claiming PDF/UA. The save draws the value in the font the
producer's `/DA` names from `/DR` (ISO 32000-2 §12.7.4.3). Where that font has no embedded program
— the PDF/UA reference suite's Form names Helvetica unembedded — the new appearance breaks ISO
14289-1 section 7.21.4.1, so the save now removes the claim, naming "a field's value was written in
its default appearance's font, which is not embedded".

## The question

1. Keep the stated loss (what is built).
2. Embed the shipped face as that font's program in the appearance's own resources, as the PDF/A
   conversion does under A47: a new font object beside the producer's, its widths the face's, which
   are Helvetica's metrics for the fourteen. The claim is then kept. The construction lives in
   `pdf-transform`'s archive today and would move to `pdf-font` or `pdf-model` (a round of its own).
3. As 2, but only where the reader's level for the claim says so.

Recommended: 2. The producer's font had no appearance of its own (A47's argument), the reader
already saw the shipped face on the screen, and the claim is the producer's work that one fill
should not cost.
