# Q2010 — Does the PDF/A correction of the `Supplement` comparison reach ISO 14289's same sentence?

Source: round 2552, ADR 4650.

## What the tree does now

ISO 14289-1 section 7.21.3.1 and ISO 14289-2 section 8.4.5.3.1 print, of a composite font whose
`CMap` is not an identity one: "the value of the Supplement key in the CIDSystemInfo dictionary of
the CIDFont shall be greater than or equal to the Supplement key in the CIDSystemInfo dictionary of
the CMap". ISO 19005 printed the same sentence, and the PDF/A Technical Working Group agreed it was
wrong and corrected it to "less than or equal to" (pdf-issues #77; ADR 3582, the archive checks the
corrected text). No erratum for ISO 14289 is held in `doc/errata`. veraPDF's PDF/UA rule checks the
printed direction (two corpus inputs, 7.21.3.1-t01-fail-c and 8.4.5.3.1-t01-fail-c).

The check reads `Registry` and `Ordering` and leaves the `Supplement` unread.

## The ask

1. **Leave it unread until the PDF/UA working group says** (the tree now). *Recommendation*: ask
   pdf-issues whether #77 applies to ISO 14289, and read whichever text it answers.
2. **Read the printed text** for PDF/UA: a font the PDF/A correction admits would fail PDF/UA.
3. **Read #77's correction** for PDF/UA too, as the same sentence's same defect.

## Meanwhile

Nothing waits on it; the two inputs stay on the list of veraPDF fails the check passes.
