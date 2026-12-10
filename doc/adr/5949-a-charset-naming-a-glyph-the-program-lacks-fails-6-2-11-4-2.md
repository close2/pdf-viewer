# 5949 — A CharSet naming a glyph the program lacks fails section 6.2.11.4.2

Session 2718. Status: **accepted** and built. Takes ADR 5888.
Context: ISO 19005-2 sections 5.1 and 6.2.11.4.2 (its second note); ISO 14289-1 sections 6.2 and
7.21.4.2; ISO 32000-1:2008 9.8.1, Table 122 (`CharSet`); ADR 3265 (the same step for `/CIDSet`);
veraPDF rule 6.2.11.4.2-1 on `6-3-5-t02-pass-a` and `7.21.4.2-t01-fail-b`.

## The reading

- Section 6.2.11.4.2's sentence asks completeness: every glyph present in the program is listed
  (cited, not quoted: `doc/third-party-data.md`). ISO 14289-1 section 7.21.4.2 states the same
  sentence, and part 4 states neither (its section 6.2.10.4.2 dropped the subclause's rules).
- The same subclause's second note says the requirement makes ISO 32000-1:2008 9.8's statements
  normative, and Table 122 defines the entry as "a string listing the character names defined in
  a font subset". A name the program does not define is not such a name, so the string is not the
  entry the table defines. This is the step ADR 3265 took for Table 124's `/CIDSet` ("a stream
  identifying which CIDs are present"), under the same subclause and its third note.
- Section 5.1 (part 2) and section 6.2 (ISO 14289-1) bind a conforming file to all of ISO 32000-1,
  the route ADR 5856 took for Table 113. It reaches the same answer; the row keeps its own clause,
  because the note names 9.8 directly, as ADR 3265's row does.
- **Verdict: a breach**, of the same requirement, in both families. The corpus names are split
  (`-pass-` in the PDF/A-1 suite, `-fail-` in the PDF/UA-1 suite) and decide nothing.

## Decision

`pdf_font::shown::charset_disagreement` returns `CharSetDisagreement { omitted, undefined }`, as
`cidset_disagreement` does. `fonts/charset-lists-every-glyph-in-the-program` records each direction
as its own finding and its `asks` line names both. `pdf_model::pdfua`'s `FontRule::CharSet` carries
the first name of either direction, as `FontRule::CidSet` does.

## Consequences

- Tests, each failing before: `a_charset_naming_a_glyph_the_program_lacks_fails` (`pdf-archive`) and
  `a_charset_naming_a_glyph_the_program_lacks_is_unmet` (`pdf-model`).
- Both corpus sources now fail the row at 2b (`/y` and `/z`; `/d`).
- For lane 4: nothing. The remedy keyed on the row is `DescriptorSetRemoved`, which takes the
  `/CharSet` out (Table 122 makes it optional) and answers either direction losslessly.
