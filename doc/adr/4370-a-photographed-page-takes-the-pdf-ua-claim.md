# 4370 — A photographed page takes the PDF/UA claim, named, rather than a Figure with invented text

Session 2511. Status: **accepted**, built. Context: review 2505's P09; `CLAUDE.md`'s third
authoring amendment (the page photographed as this reader draws it); ADR 2394, ADR 2516 (the
photographed page's leaves leave the tree); ADR 4369.

## Context

Under `text-as-image` the archive replaces a page's content with one image of the window's
rendering of it, and with `tagging-of-photographed-pages` it takes the elements' leaves that named
the page out of the tree. The image is drawn untagged. P09 found the claim crossing into the output
while the page was neither tagged nor an artifact.

Two remedies were open: tag the photograph as one `Figure` whose `/Alt` or `/ActualText` is the
page's own text from what the file states, or take the claim and name the loss.

## Decision

The claim goes, as `Unshown::PagePhotographed`, whenever any page was photographed. The `Figure`
is not written, for three reasons:

1. **Under `text-as-image` there is no text to write.** The page is photographed only where its
   readback names no character — no §9.10.2 mapping, no §14.9.4 replacement text — so any `/Alt`
   would be this program composing the description, which the amendment forbids ("it chooses no
   font and composes nothing").
2. **Under `as-if-printed` the text is named, but the structure is not.** The elements that held
   the page's headings, paragraphs and tables lose their leaves (ADR 2516); one `Figure` standing
   for the page meets ISO 14289-2 section 8.2.5.28.2's property and still fails part 1 section 7.1
   and part 2 section 8.2.2, which ask for real content in semantically appropriate elements.
3. **A claim is the producer's.** Keeping it would assert that the photograph is as accessible as
   the page the producer tagged, which nothing shows.

## Consequences

- A PDF/UA input with a photographed page keeps its PDF/A conversion and loses its PDF/UA claim,
  stated in the report and on the command line as a sentence naming part 1 sections 7.1 and 7.3.
- Should the owner want the `as-if-printed` `Figure` all the same, it attaches to
  `accessibility::bearing`'s one arm and to the photograph's content stream; it is not built.
