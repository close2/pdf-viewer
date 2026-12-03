# 4357 — Split, merge and pages carry the metadata packet, and with it the PDF/UA claim

Session 2509. Status: **accepted**, built. Context: `doc/todo/81`; review 2505's fix group
G6-rewrite-carry (P11 to P14); ADR 4346 (the one settlement); ADR 0821 section 9 (why a merge
writes no source's `/Info`); ISO 14289-1 and ISO 14289-2 clause 5, sections 7.1, 7.2, 7.4.4 and
8.2.5.2.

## Context

ADR 4346 made the three rewriting verbs say what they lose: they wrote no `/Metadata`, so every
PDF/UA input lost its claim, and `dc:title` with it, even for a rotation (2505-P11). Clause 5 of
both parts makes the catalog's packet the claim's home, and part 1 section 7.1 (part 2 section
8.11.1) requires the packet's `dc:title`, so a writer that carries no packet cannot keep the claim
however well it carries the structure tree — and the structure carry (ADR 0834) already keeps the
tree, the parent tree, `/Lang`, `/ViewerPreferences` and each page's `/Tabs`.

## Decision

1. **`split` and `pages` carry the source's packet**, as `split` already carries `/Info` and
   `pages` the permanent identifier: one source's content under that source's description. The
   claim is settled through `pdfua::settle_packet` with what the verb could not show: for `pages`,
   a page placed twice (`--insert`), whose marked content Table 355's one `/Pg` lets the tree hold
   only once (2505-P14, `Unshown::PagesCarriedUntagged`); for `split`, nothing — a piece never holds
   a page twice, and the carry drops every element and content item that reaches no page of it.
2. **`merge` carries the first contributing source's packet, and only where every contributing
   source states the same identification.** Then every source made the promise, the packet is
   where the part requires the promise and the title to be, and the merged document opens the way
   its first source did — `/Lang` and `/ViewerPreferences /DisplayDocTitle`, the title it shows,
   are first-wins already. A caller's `--info` entries are restated onto it. Otherwise a merge
   writes the packet it wrote before (the caller's entries, or none), and every claiming source is
   settled `Removed` with `Unshown::SourcesClaimDifferently`: different parts, or a claiming
   source joined to one that claims nothing, keep the weaker, which is no claim (2505-P13).
3. **A merge that keeps one claim still answers for what it joined**: a source with no structure
   tree beside one with a tree, a page placed twice, and a source using the generic `H` beside one
   using numbered headings alone (`Unshown::HeadingsMixed`; part 1 section 7.4.4, "All documents
   shall be either strongly or weakly structured, but not both"; `pdfua::Headings`) each cut the
   identification from the carried packet, every other property kept.
4. **Languages (2505-P12).** A source whose catalog `/Lang` is not the output's has it written onto
   each of its top-level structure elements that state none (§14.9.2.2; part 1 section 7.2, "Changes
   in natural language shall be declared") — the producer's value at the narrower scope.
5. **Part 2's single root.** `pdfua::check` now reads ISO 14289-2 section 8.2.5.2's one `Document`
   in the PDF 2.0 namespace under the root (`Unmet::DocumentRoot`); the carry's Annex L wrapper
   (structure module) already writes one where two sources each hold one, and `/IDTree` collisions
   are already refused by name (`Refusal::StructureConflict`, `tests/merge.rs`).

## Cost

- A merged document's packet is the first source's: its `xmp:CreateDate`, producer and
  `xmpMM:DocumentID` describe that source, not the merge. That is the price of keeping the claim
  and the title without composing a packet; a caller who states `--info` entries overrides the
  ones Table 349 maps. Where the sources do not share a claim nothing is carried, as before, and
  each packet left is named in a warning.
- The heading census is coarse: a strongly structured source that uses numbered headings too is
  read as strongly structured, and two weakly structured sources are not checked for section
  7.4.2's order across the join (each restarting at `H1` is a permitted ascent).

## Tests

`crates/pdf-transform/tests/pdf_ua_claim.rs`: `split_merge_and_pages_keep_the_claim`,
`a_merge_declares_each_sources_language`, `a_merge_of_different_parts_claims_neither`,
`a_merge_of_both_kinds_of_heading_takes_the_claim`, `a_duplicated_page_takes_the_claim`.
