# 4083 — A page read in part draws what it may, and each reading answers for itself

Session 2412. Status: **accepted**. Context: review 2391 findings Y13, Y14, Y18 and Y19; ADR
3861; ADR 3874; ADR 3893; ADR 3697; ADR 3914; ADR 1990; ISO 32000-2 §8.10.1, §12.5.6.23,
§14.7.5.2; ISO 19005-2 section 6.2.4.2.

## A page whose content does not decode whole (Y13)

`undrawn`'s search, which decides whether an original copied for a redacted page is drawn by
anything else, read each page's `/Contents` through `Page::content`, which drops the decode
report. A page whose content stopped at damage or under a filter this reader refuses was read as
drawing nothing past that point, so an inherited form it names could be found undrawn and take
the redacted page's edit in its own place; a reader recovering more of that stream would then
draw the edited form there. The search now reads the page through `content_with_report`, and
where any issue is reported it reaches every entry of the page's resources, which is what it
already did for a form that does not decode. Such a page counts as drawing everything it can
name: the original stays whole, and the redacted page keeps its own copy. This costs at most a
copy that a cleverer reading could have saved, and that is the direction ADR 3874 says the
search errs in.

## An adopted form's sequences (Y14)

When `adopt` lets a page's copy of a form take the original's place, the marked-content
sequences the removal reached in it are in the original's own stream. The structure tree
already names them there, through the producer's `/Stm` reference. `adopt` now clears the copy
index those sequences carried while the form was private. `traces::marks_of` therefore counts
each such sequence once, in place, and adds no second reference to the same `(/Stm, /MCID)`.

## Two readings of section 6.2.4.2 (Y18)

Two requirements share `Rewrite::ProfileAlternateWritten`: the tags a permitted edition
requires, and the edition a header claims. `Alternates::of` now keeps the obstacle of each
reading beside the readings that can be answered, and merges only those readings' profiles and
device families. `decide` refuses a requirement with its own reading's obstacle (an iccMAX
profile drawn through refuses the edition row only). The other requirement is answered by its
alternates as it was before ADR 3914.

## A second leading reaches what the form invoked (Y19)

The survey walks a form once per page, and ADR 3893 clears a form's recorded leading when a
second `Do` on that page invokes it under another. Forms reached through it were not revisited.
The walk now records, for each stream, which nested streams it reached. For each one it notes
whether that stream began in the leading and in the colour spaces its parent began in. A revisit
that clears the parent's leading, or sets its colour spaces to `UNCOUNTED` (ADR 3697), clears the
same record of every stream reached that way, transitively. The test compares values, so a `TL`
that restates the inherited leading is counted as inherited. That can only clear a record that
would have held. It never keeps one that should not.
