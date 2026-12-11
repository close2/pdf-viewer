# 6590 — One reading of a Type 3 font's encoding, held by `pdf-font`

Session 2798. Status: **accepted**, built in `crates/pdf-font/src/shown.rs` (`type3_encoding`), which
`crates/pdf-archive/src/table/fonts.rs` re-exports. Context: ADR 6560, whose last paragraph left this; ADRs 5885
and 4887. Clauses: ISO 32000-2 §9.6.4 step a), §9.6.5.1, §9.6.5.3, Tables 110 and 112; ISO 19005-2 section
6.2.11.7.2; ISO 14289-1 sections 7.21.7 and 7.21.8.

## Context

ADR 6560 made `pdf_archive::type3_encoding` look a code up through the encoding's base and left a second copy,
`pdf_font::shown::type3_encoding`, reading `/Differences` alone under its two readers: `type3_notdef_codes`
(ISO 14289-1's `.notdef` check) and `unlisted_glyph_name`, which decides section 6.2.11.7.2's second exemption
for this validator and ISO 14289-1 section 7.21.7's for `pdf_model::pdfua`. Two readings of one array is what
ADR 6560's own argument for a public function warns against: one could exempt a font that the other derives
nothing for.

## Decision

The reading ADR 6560 settled lives in `pdf_font::shown::type3_encoding`, beneath every crate that asks, and
`pdf_archive::type3_encoding` is its re-export, so the converter's callers keep their path. Test:
`a_type3_code_its_base_encoding_names_is_read_through_the_base`, failing before.

## What moves

- `type3_notdef_codes` cannot move: a base leaves a code it does not name unencoded, never `.notdef`, so only
  `/Differences` names one, as before.
- `unlisted_glyph_name` cannot move either. Every name the three bases Table 112 permits give a code is a row of
  the Adobe Glyph List or a named character of the Symbol font
  (`every_name_a_permitted_base_gives_a_code_is_in_either_list`, which also names a planted name outside both),
  so a code its base names never rules the exemption out, as a code with no name did not.
- Nothing draws through the function: `pdf-model`'s `type3.rs` draws by its own lookup, which read the base
  already. The record's gates say what the corpus and the golden pages did.
