# Q1767 — A redaction removes a Figure's description. Does the element go, or does the claim?

Source: review 2505, finding P08. `doc/questions/A834` (redaction physically removes, never covers).
ISO 14289-1 section 7.3 and ISO 14289-2 section 8.2.5.28.2. `doc/todo/81`.
Status: **open** — answered when `A1767-a-redacted-figure-loses-its-description-what-then.md` exists beside this file.

## Why it needs the owner

When a redaction region reaches a structure element's content, the removal drops that element's
`/Alt`, `/ActualText` and `/E`. It also drops the ancestors' `/Alt`, `/ActualText` and `/E`. This
is right, because a description of removed content would leak it. In a PDF/UA document, though,
14289-1 section 7.3 says "Figure tags shall include an alternative representation or replacement text", so
the redacted file no longer meets the part it claims. Writing a new description, such as
"redacted image", would be text this program composes. That is on the far side of the authoring
line, like `/OverlayText`.

## Options

1. **A Figure whose content was wholly removed is pruned**, with its parent-tree entries, so there
   is nothing left to describe. **One partly removed keeps no description, and the output drops its
   PDF/UA identification**, with the loss named in the report.
2. **Every redaction that reaches tagged content drops the PDF/UA identification**, named. This is
   simpler, and loses the claim more often.
3. **A description is composed** (an authoring amendment). This is not recommended.

## Recommendation

Option 1. Pruning invents nothing: the element no longer marks anything. Removing the claim is
todo 81's stated loss. Meanwhile redaction keeps the claim (P01), and the fix round takes P07 first,
which needs no answer.
