# 4464 — A tagged document's unreached page is read in drawing order

Session 2525. Status: **accepted**. Context: the owner's `doc/questions/A1675` (Q1675 option 1,
2026-12-03); review 2481 finding A05; ADRs 1393 and 3993; ISO 32000-2 §14.8.2.5.1, §12.4.3,
§14.7.

## The decision

ADR 3993's drawing-order text now also covers a page whose document states a `/StructTreeRoot` that
does not reach it (`Tagging::Unreached`, either `marked` value). `viewer_core` computes
`PageStructure::drawn` for these pages the same way as for an untagged page: §12.4.3's article order
where a thread has beads on the page, and §14.8.2.5.1's page content order otherwise, with artifacts
left out.

`viewer_accessibility::tree` keeps ADR 1393's sentence unchanged, because it is about the document
and stays true. Where the page has text, the same disclaimer an untagged page carries follows it:
which order the text is in, and that the author did not state it as a reading order. The text runs
come next, directly under the page node. No structure is invented. A reached page still has no
`drawn` text.

**Only declared artifacts are left out of that text.** §14.8.2.2.2 says "Any content that is not
included in the structure tree is an artifact". In a document whose `/MarkInfo` claims §14.8, that
makes every glyph of an unreached page an artifact by absence, so leaving such artifacts out would
publish nothing. The owner chose this case knowingly: under option 1 the `marked: true` sentence
"keeps saying the producer left the content out". So the text leaves out only what a producer
declared an artifact (an `/Artifact` sequence or element) and keeps what is an artifact only by
absence. The sentence before the text calls that content the producer's omission, and it never
claims the content is decoration. An untagged document has no artifacts by absence, so its text
is unchanged.

The accessibility census counts these pages separately. It calls drawing-order text an invention
only on a page that the structure reaches.

## Not taken

Q1675 option 2, the unmarked remainder of a reached page, can follow in a round of its own. It needs
care where marked content without an `/MCID` sits inside a reached element's range.

## Cost

An unreached page's tree grows by one run per line, as an untagged page's already did.
