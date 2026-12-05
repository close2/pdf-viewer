# 4633 — A freed object joins the free list under its next generation

Session 2550. Status: **accepted**, built. Context: ISO 32000-2 §7.5.4, §7.5.6, §7.5.8.3 and
Annex H.7.4; Errata Collection 3's Issue #147; ADR 0803; ADR 3018 section 3, which this supersedes;
record 2546's left finding 1.

## Context

`write::incremental_update_freeing` wrote every object an update deletes as `0000000000 65535 f`:
§7.5.4's second mechanism, "other free entries that link back to object number 0 and have a
generation number of 65,535, even though these entries are not in the linked list itself". ADR
0803 chose it because NOTE 3 said an update's subsections could not start at object 0; ADR 3018
kept it on a second reason once Issue #147 struck that sentence, that the list's earlier links
stand in sections the update does not rewrite.

The second mechanism describes entries a table *may* contain. It is not what the clause says of a
deletion, which has its own two `shall`s: "When an indirect object is deleted, its cross-reference
entry shall be marked free and it shall be added to the linked list of free entries. The entry's
generation number shall be incremented by 1". A detached 65,535 entry meets neither. veraPDF
refused five `ReplacePage` outputs of the PDF/UA corpus walk on these bytes (record 2546); that
was the evidence, and the clause is the reason.

## Decision

1. An update that frees objects restates object 0 at generation 65,535 and threads the freed
   entries into the list at its head, in ascending order: object 0 links to the first, each to the
   next, and the last to the object the file's newest statement of object 0 named — Annex H.7.4's
   stage 3 where that is 0. Head insertion answers ADR 3018's objection: no earlier link changes,
   so nothing outside the update's own section needs rewriting. Both forms are written, the table's
   first field and Table 18's type 0 second field.
2. Each freed entry's generation is its object's plus one. An object already at 65,535 has none
   past it; the entry keeps 65,535, which §7.5.4 says "shall never be reused", and still joins the
   list, because "shall be added" names no exception.
3. The newest statement of object 0 is read from the chain by `xref::sections`, whose
   `SectionRecord::free_list_head` carries it: a classic section's object 0 `f` entry's first field,
   or a stream's type 0 record for object 0, found by its place in `/Index` outside the record
   loop. No reader resolves through it, and nothing on the opening path asks for it. A chain that
   never states object 0 is read as an empty list. A head naming an object freed again closes the
   list at 0 rather than on itself.
4. A file written whole (`serialize`, `linearize`, `fresh_copy`) numbers its objects without a gap
   and writes no freed object, so object 0 linking to 0 is the whole list there; a test now says so.

## Consequences

Every update that deletes restates object 0, one more entry (twenty bytes, or seven in a stream).
The §7.5.4 and §7.5.6 ledger notes and Table 18's note describe the list rather than the detached
entry. `incremental_update.rs` holds the clause's chain over two updates in both forms and the two
last generations; `fresh_copy.rs` holds the whole file's list.
