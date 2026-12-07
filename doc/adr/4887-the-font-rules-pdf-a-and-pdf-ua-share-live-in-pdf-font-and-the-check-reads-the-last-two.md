# 4887 — The font readings PDF/A and PDF/UA share live in `pdf-font`, and the check reads the last two

Session 2585. Status: **accepted**. ISO 14289-1 sections 7.21.6 and 7.21.7; ISO 14289-2 sections
8.4.5.7 and 8.4.5.8; ISO 19005-2 sections 6.2.11.6 and 6.2.11.7.2; ISO 19005-4 section 6.2.10.6;
ISO 32000-2 §9.6.5.4. After ADRs 4649, 4650, 4686 and 4687.

## Context

The brief said `pdf-archive` judges the font dictionary rules and `pdf-model` cannot call it. That
premise had already been answered. ADR 4649 moved the dictionary readings into `pdf_font::stated`,
and ADR 4686 moved the content-decided readings (embedding, glyphs defined, widths, `CharSet`,
`CIDSet`, `.notdef`) into `pdf_font::shown`. ADRs 4650 and 4687 built the check's halves from them.
Two readings were left in `pdf-archive` alone, and the check did not read their sentences:
- the `cmap` paragraphs on a rendered `TrueType` program;
- the Type 1 and Type 3 `/ToUnicode` exemption "where the glyph names of the glyphs referenced are
  all contained in the Adobe Glyph List or the set of named characters in the Symbol font".

## Decision

**The boundary stays where ADRs 4649 and 4686 drew it.** `pdf-font` holds what a font's
dictionaries and program say. Each caller keeps its population, its clause numbers and its report.
`pdf-archive` depends on `pdf-model`, so `pdf-model` cannot call down into the archive. `pdf-font`
sits under both, so no cycle and no new crate is needed. These now move into `pdf_font::shown`:
- the three named subtables;
- `CmapWording` and `cmap_admits`;
- `differences_without_unicode_cmap`;
- `subtables_as_words`;
- `name_in_either_list` and `unlisted_glyph_name`.

The archive's four rules call them, and their findings' wording is unchanged.

**The wordings come in pairs.** ISO 14289-1 section 7.21.6 prints ISO 19005-2 section 6.2.11.6
word for word: "one or several non-symbolic cmap entries", and for a symbolic font "exactly one
encoding" or at least Microsoft Symbol. ISO 14289-2 section 8.4.5.7 prints ISO 19005-4's named
subtables: Microsoft Unicode or Macintosh Roman for a non-symbolic font, and Microsoft Symbol or
Mac Roman for a symbolic one. So the reading takes a `CmapWording`, not a standard. Part 2 writes
"the Mac Roman (1, 0 - Platform ID = 1, Encoding ID = 1)". The pair and the parenthesis disagree;
the pair and the name both say (1, 0), §9.6.5.4's Macintosh Roman, and that is what is read.

**What the check now reads** (`pdfua::content`, over the content survey):
- `CmapSubtables`: a rendered `TrueType` font's program inventory, against its part's wording;
- `DifferencesWithoutUnicodeCmap`: a non-symbolic font's `Differences` with no (3, 1);
- `ToUnicodeGlyphName`: a Type 1 or Type 3 font with no `ToUnicode` that references a name in
  neither list, over every string shown, since both parts bind fonts "regardless of their rendering
  mode usage".

## Consequences

After this, part 1 section 7.21 and part 2 section 8.4.5 have no sentence the check leaves unread
for lack of a reading. The `Supplement` comparison of 7.21.3.1 and 8.4.5.3.1 is still not read, but
that waits on pdf-issues #77 (`A2010`), not on any code.
