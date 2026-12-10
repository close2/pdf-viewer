# 5637 — A verdict names the objects its unchecked rows did not judge

Session 2679. Status: **accepted**.
Context: review 2320, L11 (G6); reviews 2341 and 2380, which repeat it; ADR 0947 (the second verdict).

## Context

The converter writes a file only if a second validation of its output conforms, and that verdict
licenses everything it wrote. Four kinds of object it writes fall under rows that are `Unchecked`:
font programs (`fonts/font-programs-conform-to-their-own-specifications`), ICC profiles in colour
spaces and as destination profiles (`graphics/icc-profiles-conform-to-a-permitted-edition`,
`…-to-the-version-they-name`, `graphics/destination-profile-conforms-to-an-icc-edition`) and XMP
packets (`metadata/xmp-packets-meet-the-xmp-serialisation`). The report already lists every
unchecked row with its reason, but that is a sentence about the requirement, the same in every
report; it does not say that *this* file holds a font program nobody judged.

The rows stay unchecked for the reasons they state: two of ISO 19005-2's four ICC editions and
ISO 16684-1's sections 7.3 to 7.9 are not held, and judging a font program against its format is
a validator of sfnt, CFF and Type 1 that this tree does not have. Closing any of them from another
validator's reading is what principle 5 forbids.

## Decision

`pdf_archive::unjudged(document, &report)` names, for each unchecked row whose subject is an
object, the objects of this file that fall under it, through the same bounded `Named` a failed
row's objects use. A walk per row sits beside the row in its table module; `unjudged::POPULATIONS`
maps rows to walks, and a test holds every entry to a row that exists and is still unchecked, so a
row that becomes checked leaves the list in the same change. The entries are not findings and do
not move the verdict.

The converter's half — intersecting the list with the objects it wrote and carrying the
intersection in its report as the review's `writer_unchecked` — is in `pdf-transform`'s archive
module, which lane 4 holds; it is left to that lane rather than written across the boundary.

**Not done: a strict re-read of each writer's output inside the validator.** The review's other
suggestion is a narrower check of this program's own writers. A reader's refusal of a program is
already judged (`fonts/font-programs-filed-by-their-format` reads `FontError::Malformed`), and the
required tags of the held ICC editions are judged by their row; anything stricter is the format
validator the row's reason says is absent, and a writer's tests are where its output is held to
its format.

## Consequences

- A conversion can say by name which written objects its licence did not cover, once lane 4 wires it.
- A row whose subject is not an object (a clause family, a signature population) is absent from the
  list, and its *not checked* reason is all that can be said of it.
