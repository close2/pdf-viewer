# 6560 — A Type 3 code is looked up through its encoding's base

Session 2794. Status: **accepted**, built in `crates/pdf-archive/src/table/fonts.rs` (`type3_encoding`).
Context: ADR 5885 (a Differences array over a predefined base), ADR 6557's census, `pdf-model`'s
`type3.rs`. Clauses: ISO 32000-2 §9.6.4, §9.6.5.1, §9.6.5.3, Tables 110 and 112; ISO 19005-2 section
6.2.11.4.1.

## The disagreement

pdf.js's `issue19532` claims 2b and shows codes 66, 84, 97 and others in a Type 3 font whose encoding is
`<< /BaseEncoding /WinAnsiEncoding /Differences [ ] >>`; through WinAnsi each names a `/CharProcs` key.
veraPDF passes it; this tree failed `fonts/embedded-programs-define-every-glyph-shown`, because
`pdf_archive::type3_encoding` read the `/Differences` array alone.

## Reading

§9.6.4's step a) looks a code up "in the font's Encoding entry, as described in 9.6.5", whose General
subclause admits a predefined encoding's name or a dictionary, and Table 112 makes a dictionary's
`/BaseEncoding` the encoding its `/Differences` amend. Table 110's sentence that the array "shall specify
the complete character encoding for this font" binds the file; it is not the shape of the lookup, and the
renderer already draws a Type 3 glyph through the base. ADR 5885 counts this very shape as the predefined
encoding. **Ours was wrong**: the glyphs the file renders are `/B`, `/T`, `/a`…, and the font defines each.

## Decision

`type3_encoding` fills the table from a permitted base, a named `/Encoding` or a dictionary's
`/BaseEncoding`, and lets `/Differences` replace codes in it; no base, no default. It answers one name per
code, in code order, since a later name replaces an earlier one at its code (§9.6.5.1). Every reader of the
function moves with it: the glyph row, the Type 3 width row (now over base-named codes too), section
6.2.11.7.2's second exemption, and the converter's `ToUnicode` derivation and Type 3 widths. `pdf-font`'s
own `type3_encoding` still reads the array alone; its readers, `.notdef` codes (a base names none) and
`unlisted_glyph_name`, are a later round's, with `pdf-model`'s gates. Test:
`a_type3_code_its_base_encoding_names_reaches_that_glyph`, failing before.
