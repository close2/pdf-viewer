# 3993 — An untagged page is read in drawing order

Session 2356. Status: **accepted**. Context: `doc/questions/A1193` (Q1193 option 1, the owner,
2026-11-28); review 2325 finding Y14; ISO 32000-2 §14.8.2.5.1, §12.4.3, §14.7.

## The decision

A page of a document with no `/StructTreeRoot` publishes its text to the accessibility tree.
`viewer_core::PageStructure::drawn` carries it as `TextLine`s in one of two orders the standard
defines, and neither is a guess: §14.8.2.5.1's page content order, "defined by the sequencing of
graphics objects within a page's content stream", or, where a §12.4.3 thread has beads on the
page, the glyphs inside each bead's `/R` (the first bead in thread order whose rectangle holds the
glyph's centre), bead by bead, then what no bead covers in page content order. Nothing is sorted by
position. §14.8.2.2 artifacts are left out.

`viewer_accessibility::tree::build_drawn` puts the lines as text runs directly under the page node,
after a sentence saying the document states no logical structure, which order follows, and that the
author did not state it as a reading order. No paragraph, heading or role is inferred.
`tree::build` keeps its signature, so a caller with no text states nothing, and
`PageView` is unchanged.

The accessibility census counts the pages (`untagged pages publishing their text in drawing
order`), checks each line's characters against its text, and calls drawing-order text on a tagged
page an invention.

## Cost

An untagged page's tree grows by one run per line. `quorra-confined` does not yet carry the text
across its pipe (`Structured` has no field for it), so the confined window publishes the sentence
alone. Review 2325's Y07 (links and annotations on untagged pages) is not taken here.
