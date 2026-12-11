# 6645 — A code a Type 1 program leaves to its fill selects `.notdef` by name

Session 2805. Status: **accepted**, built in `crates/pdf-font/src/type1.rs` (`Program::code_to_glyph`) and
`crates/pdf-font/src/shown.rs` (`notdef_reference`), which `crates/pdf-archive/src/table/fonts.rs`
(`no_notdef_glyph_shown`, `references_an_unlisted_glyph_name`) and `pdf_model::pdfua` read. Context: ADR 6621, whose
round left this; ADR 2956. Clauses: ISO 32000-2 §9.6.5.1 (Table 112) and §9.6.5.2; ISO 19005-2 sections 6.2.11.7.2
and 6.2.11.8; ISO 19005-4 section 6.2.10.9; ISO 14289-1 section 7.21.8.

## The question

A simple Type 1 font whose dictionary names no `/Encoding` takes its program's own encoding as the base (Table 112),
and §9.6.5.2 says what that is:

> A Type 1 font's built -in encoding shall be defined by an 'encoding' array that is part of the font program, not to
> be confused with the Encoding entry in the PDF font dictionary.

A custom array is built by the Adobe Type 1 Font Format's `0 1 255 {1 index exch /.notdef put} for` before its
assignments, so a code no assignment reaches is named `.notdef` by the program's own bytes. ADR 2956 draws it so,
at the drawing step and not in the code table, which stays the instrument for codes that reached no glyph of their
own. The name went with the glyph: `LoadedFont::selected_glyph_name` answered nothing for such a code, so section
6.2.11.7.2's second exemption (a Type 1 font excused its `ToUnicode` map where every glyph name it references is in
the Adobe Glyph List or the Symbol set) was not ruled out by it, though the code draws `.notdef`.

## The decision

**The name table carries the program's name for every code its encoding names**: `Program::code_to_glyph` fills each
`builtin_names` slot the code table leaves empty from `read-fonts`' `Encoding::glyph_name`, which reads the fill as
`.notdef` for a custom array and the predefined encoding's own name for `StandardEncoding`. The code table is not
touched, so the three instruments ADR 2956 protects read what they read before.

**Section 6.2.11.8's row asks the same name.** The brief's premise was that the row already reported such a show; it
did not. `notdef_reference` answered from the code table alone, and the table holds no glyph here, so neither row
judged the code. It now also answers `Glyph0` for a code the table leaves without a glyph whose selected name is
`.notdef`, in a font that is not substituted: the drawing step draws glyph 0 for it, and the name is the program's
statement rather than this reader's. One reading, the selected name, answers both rows.

Test first: `a_code_the_program_encoding_leaves_unset_selects_notdef_by_name` failed on the name (`None`) and then on
`notdef_reference` before the two changes. It shows code 66 through the fixture program, whose array assigns 65 alone.

## Evidence

A planted file from round 2802's copy of veraPDF's `6-2-11-8-t01-fail-a`, its CFF program replaced by
NimbusSans-Regular's Type 1 program under `/FontFile`, the program's `StandardEncoding` replaced by a custom array
assigning 65 and 66, the font dictionary's `/Encoding` removed, `<00>` shown; the control shows `<41>` with its
width stated. Both share two artefacts of the plant: an XMP stream with no end-of-line before `endstream` and a
length that does not match it.

| file, target | this tree | veraPDF 1.30.3 |
|---|---|---|
| fail, 2b | 6.2.11.4.1, 6.2.11.8 | 6.2.11.5 |
| fail, 2u | 6.2.11.4.1, 6.2.11.7.2, 6.2.11.8 | 6.2.11.5, 6.2.11.7.2 (test 2) |
| fail, 4 | 6.2.10.4.1, 6.2.10.9 | 6.2.10.5, 6.2.10.7 (test 1) |
| control, every target | the artefacts only | the artefacts only |

Section 6.2.11.7.2 agrees at the clause, and veraPDF again gets there through test 2, the U+0000 it derives for the
glyph (ADR 6621). veraPDF does not report section 6.2.11.8: it sees no `.notdef` in a slot the program's own array
fills with that name, which is the reading this ADR corrects in ours. Its 6.2.10.7-1 at 4 is ADR 6621's finding
again. Two other disagreements are older than this change and are not settled here. This tree's
6.2.11.4.1 counts a `.notdef` reference as a glyph the program does not define (`shown::defines`), as it does for
every code that selects glyph 0. And veraPDF's 6.2.11.5 compares the dictionary's width with `.notdef`'s, while this
tree's width row reads `program_advance`, which finds no glyph in the code table for the fill.

## Left

The width row's reading of the same code: `LoadedFont::program_glyph` leaves the fill unanswered, so section
6.2.11.5 compares nothing where the drawing step draws `.notdef`. A bare CFF's built-in encoding leaves an
unencoded code with neither glyph nor name in the same way; deciding it needs Technical Note #5176's statement,
which this tree does not hold.
