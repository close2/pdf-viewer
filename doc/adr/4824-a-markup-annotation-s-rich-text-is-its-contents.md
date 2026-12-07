# 4824 — A markup annotation's rich text is its `/Contents`

Session 2577. Status: **accepted**. ISO 14289-2 section 8.9.2.3; ISO 32000-2 §12.5.6.2 (Table
172); XFA 3.3 chapter 27; ADRs 1634, 4346, 4753, 4765.

## Context

Section 8.9.2.3: "When both RC and Contents entries are present, they shall be textually
equivalent." Nothing read it.

## Decision

For an annotation of section 8.9.2.3's markup types stating both entries, `/RC` (Table 172's "text
string or text stream", rich text as XFA 3.3 describes it) is read for its characters as chapter 27 lays them out, and compared with
`/Contents` by `rich_text::same_characters`: the same words in the same order, so a paragraph break is
a line end and a run of spaces one space — the comparison ADR 1634 makes between `/RV` and `/V`.
A difference is `Unmet::AnnotationRule` at 8.9.2.3.

A rich text string that is not well formed (`rich_text::well_formed_characters` answers `None`
where the tokenizer refuses it or a reference was kept as written) or is past the popup's
`MAX_RICH_TEXT` is not compared: what it states is undecided, not different.

The viewer's save asks the same reading of each markup annotation it adds to a part 2 file, and
names `Unshown::RichTextNotContents` where it differs (ADR 4346): both texts are the person's or the
imported file's, and choosing one is not this program's. It reads `/RC` from the document, so an
imported `/RC` stream the update itself writes is not compared.

## Consequences

The 37 has no 8.9.2.3 input, so none moves; the fixtures are in `pdfua/tests.rs` and
`viewer-core/tests/pdf_ua_claim_on_save.rs`.
