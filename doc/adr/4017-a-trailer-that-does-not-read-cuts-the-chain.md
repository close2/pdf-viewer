# 4017 — A trailer that does not read cuts the chain

Session 2362. Status: **accepted**. Context: ADRs 2526, 3257, 3477; review 2326 finding F03;
ISO 32000-2 §7.5.5, §7.5.6.

## The decision

A section whose trailer could not be read ends the `/Prev` walk as a cut chain (`chain_cut`,
`XREF_CHAIN_CUT`), not as a complete one. The numbers below the newest trailer's `/Size` that no
section read describes then go to their own headers, which is ADR 2526's recovery. The sections
are not rebuilt by a scan, because the newer sections read, and §7.5.6 lets them decide every
number they describe.

§7.5.6 links each update to the one before it only through the trailer's `/Prev`. So a trailer that
does not parse, or is not found, says nothing about the sections before it. Before this, it read as
an empty dictionary with no `/Prev` and the walk stopped as though the file had no older sections.
Objects only those sections define read as null.

`find_trailer_from` (a section that ends without its `trailer` keyword) now stops its forward search
at the next `startxref`. §7.5.5 puts a section's trailer before the `startxref` of its update, so a
trailer past that point is the next update's. Its `/Prev` names this same section, which turned a
missing keyword into a cycle, and the cycle ended the chain as complete.

## The cost

A file with an unreadable trailer now pays for the header scan that ADR 2526 already costs a cut
chain, plus the compressed-object recovery of a cut chain. Only damaged files pay this.

The test is `a_section_without_its_trailer_does_not_hide_the_older_sections` in
`crates/pdf-syntax/tests/reader_review_2326.rs`. It has two cases: the keyword missing, and the
keyword followed by a string.
