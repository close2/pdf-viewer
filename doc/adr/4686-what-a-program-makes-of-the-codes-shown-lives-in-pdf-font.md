# 4686 — What a program makes of the codes shown lives in pdf-font

Session 2557. Status: **accepted**. ADR 4649 (the dictionary readings, `pdf_font::stated`); ADR 4687.

## Context

ISO 19005-2 sections 6.2.11.4 to 6.2.11.8 and ISO 14289-1 sections 7.21.4 to 7.21.8 (ISO 14289-2
sections 8.4.5.5, 8.4.5.6 and 8.4.5.9) state the same sentences about a font's embedded program:
embedded where used for rendering, every glyph referenced defined, widths consistent "no more than
1/1000 unit", `/CharSet` and `/CIDSet` listing what the program holds, no `.notdef` shown. `pdf-archive`
read them privately; the PDF/UA check in `pdf-model` needs the same readings.

## Decision

`pdf_font::shown` holds them: `embedding`, `with_its_own_program`, `program_glyph_count`,
`notdef_reference`, `defines`, `width_disagreement` with `consistent`, `charset_omissions`,
`cidset_disagreement` and `type3_notdef_codes`. `pdf-archive`'s rules call them, their populations,
clauses and wording unchanged; `pdf_model::pdfua` calls them over the fonts its survey saw shown.

## Consequences

One reading of a program for both families of standards, as ADR 4649 did for the dictionaries. The
archive's existing tests are the readings' regression tests.
