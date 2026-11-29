# 4038 — A `/Redact` annotation draws no original, and a page's own draw keeps the producer's entry

Session 2399. Status: **accepted**. Context: review 2387 finding Y13; review 2391 finding Y05;
ADR 3861; ADR 3873; ADR 3945; ISO 32000-2 §7.8.3, §12.5.6.23, Table 195.

## `/RO` (Y13)

The finding read that a `/RO` form naming a form the removal edited redraws the producer's
original over the emptied region. Tested, it does not: the overlay is a page resource like any
other, carried through the page's own copies, so its `Do` of the edited form reaches the page's
copy, and with a second page drawing the form the redacted page still places no covered word.
What the test did find is that `undrawn` counted the `/Redact` annotation's `/RO` (and `/AP`) as a
draw of the original. The output carries no `/Redact` annotation, and its overlay draws the
copies, so the original was kept beside the copy for nothing — not written, since nothing reached
it, but reported as kept, a 2324-D16 warning about content the file did not hold. A redacted
page's `/Redact` annotations are now passed over by that search, so the copy takes the original's
place where nothing else draws it, and the warning fires only where an original is in fact kept.

## A direct entry a form without resources drew (Y05)

ADR 3873 names, in the page's own resources, the replacement of a direct shading or pattern
entry a form without `/Resources` drew under the region, so the producer's entry is not carried
for nothing. Where the page's content, or another form resolving in the page's resources, also
draws that entry outside every region, the replacement's holes — placed for the form's
transform — landed on that other draw, outside the region. Every draw through the page's own
resources that asks nothing destroyed now records the entry, and such an entry keeps the
producer's in the page's resources; the form's copy names the replacement in resources of its
own, as before. The producer's data stay in the file for the draw that shows them, which is the
module's rule for any placement elsewhere.

A pattern painted by an image mask or a `sh` inside a pattern cell is not recorded; those draw
through the cell's own resources or are refused where they meet the region.
