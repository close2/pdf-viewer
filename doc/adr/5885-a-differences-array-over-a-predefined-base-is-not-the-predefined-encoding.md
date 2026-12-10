# 5885 — A Differences array over a predefined base is not the predefined encoding

Session 2710. Status: **accepted**.
Context: ISO 19005-2 section 6.2.11.7.2; ISO 32000-1 §9.10.2 and Table 112 (§9.6.5); ISO 14289-1
section 7.21.7, which shares the reading through `pdf_font::stated::to_unicode_owed` (ADR 4887);
ADR 5855, which left `029016` open.

## Context

veraPDF fails 6.2.11.7.2-1 on the 2u output of `govdocs1-error-pdfs/error_set_2/029016.pdf`; our
presence row, `fonts/to-unicode-present`, said nothing. ADR 5855 suspected the survey's string
budget. It is not that: a probe of the output shows both Type 3 fonts (objects 226 and 247) with
`shown_complete` true and `unlisted_glyph_name` finding `C32`. The silence is the **first**
exemption. Each font's `/Encoding` is `<< /BaseEncoding /WinAnsiEncoding /Differences [0 /C0 /C1 …] >>`,
and `to_unicode_owed` excused any font whose base encoding name was one of the three predefined
encodings, whatever its `/Differences` said.

## The reading

**Type 3 is inside the clause**: its second exemption names Type 1 and Type 3 fonts by the glyph
names they reference (ADRs 0924, 1115, 4887), and neither the first exemption nor the base clause
treats a Type 3 font apart. The question is what "uses a predefined encoding" means.

- ISO 32000-1 §9.10.2, the method the clause sends a reader to, states two routes for a simple font
  apart: one "that uses one of the predefined encodings MacRomanEncoding, MacExpertEncoding, or
  WinAnsiEncoding", **or** one "that has an encoding whose Differences array includes only character
  names taken from the Adobe standard Latin character set and the set of named characters in the
  Symbol font". If a base encoding carried its differences with it, the second route would be empty.
- Table 112 makes a Type 3 font's `/Encoding` a dictionary "whose Differences array shall specify the
  complete character encoding for this font": the base is not what names the glyphs.

So a dictionary over a predefined base is that encoding only while its `/Differences` names no glyph.
Where it names one, a Type 1 or Type 3 font is settled by the names it references (the second
exemption, which is §9.10.2's second route narrowed to the glyphs referenced), a symbolic TrueType
font owes a map, and a non-symbolic one stays exempt by the fourth. **Ours was wrong; veraPDF's
verdict on `029016` agrees with the clause.** The names `/C0` to `/C255` are in neither list.

## Decision

`pdf_font::stated::uses_a_predefined_encoding` is the first exemption: a name, or a dictionary whose
`/BaseEncoding` is one of the three and whose `/Differences` names no glyph. `to_unicode_owed` asks it.

## Consequences

- Tests: `a_differences_array_over_a_predefined_base_is_not_the_predefined_encoding` (`pdf-font`) and
  `a_type3_font_over_a_predefined_base_is_judged_by_the_names_it_shows` (`pdf-archive`), each failing
  before.
- `fonts/to-unicode-maps-every-shown-code` asks the same exemptions, so it now reaches such a font
  carrying a map too. ISO 14289-1 section 7.21.7's checks in `pdf-model` read the same function; the
  clause there points at §9.10.2 directly, which is this reading's ground.
- For lane 4: a 2u or 2a conversion of such a font must now write a `/ToUnicode` or refuse. The
  converter's map derivation (§9.10.2's second method run backwards) refuses a code whose name is in
  neither list, so `029016` at 2u moves from *written* to *refused* unless the converter takes the
  names from another source the file holds — which, for `/C32`, it does not.
