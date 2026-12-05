# 4650 — The PDF/UA check reads the font rules a font's dictionaries decide

Session 2552. Status: **accepted**. ADR 4649; ISO 14289-1 section 7.21; ISO 14289-2 section 8.4.5;
`doc/questions/Q2010` and its answer A2010.

## Context

ISO 14289-1 section 7.21 and ISO 14289-2 section 8.4.5 bind some rules to every font in the file
("any given composite (Type 0) font within a conforming file", "All non-symbolic TrueType fonts",
"The font dictionary of all fonts, regardless of their rendering mode usage") and others to fonts
"used for rendering" or to the glyphs a content stream references.

## Decision

`pdfua::fonts` reads, over every font a resource dictionary beneath a page names (the page's, its
forms', patterns', Type 3 glyphs' and annotation appearances', `resource_walk`), each indirect one
once:

| rule (part 1 / part 2) | read |
|---|---|
| 7.21.3.1 / 8.4.5.3.1 `Registry`, `Ordering` | checked, unless the `CMap` is `Identity-H` or `-V` |
| 7.21.3.1 / 8.4.5.3.1 `Supplement` | **not checked**: both parts print "greater than or equal to", the sentence ISO 19005's working group corrected to "less than or equal to" (pdf-issues #77, ADR 3582); left unread until the PDF/UA working group says whether #77 reaches ISO 14289 (`doc/questions/A2010`) |
| 7.21.3.2 / 8.4.5.3.2 `CIDToGIDMap` | checked |
| 7.21.3.3 / 8.4.5.4 `CMap` embedded or predefined; `WMode` agreement; `UseCMap` | checked |
| 7.21.6 / 8.4.5.7 encoding of a non-symbolic `TrueType` font, its `Differences` names, a symbolic one's `Encoding` | checked |
| 7.21.7 / 8.4.5.8 `ToUnicode` absent where no exemption the dictionary can show applies; its values | checked; part 1 exempts Adobe-Korea1, part 2 Adobe-KR |
| 7.21.4.1 / 8.4.5.5.1, 7.21.4.2, 7.21.5 / 8.4.5.6, the `cmap` subtables, the Type 1 and Type 3 glyph-name exemption, 7.21.8 / 8.4.5.9 | **not read**: each needs the glyphs a content stream shows |

A font a resource dictionary names and no content stream selects is in the file, so for the rules
read the stated population is the clauses' own and over-reads nothing.

## Consequences

Over the PDF/UA samples, 36 of the 47 font inputs leave the list of veraPDF fails the check
passes; the eleven left are the content-walk rules (nine) and the supplement (two, a `CIDFont` of
supplement 2 under a `CMap` of 3, which the printed text refuses and #77's correction admits). No input veraPDF
passes, and no reference-suite or techniques input, is newly refused. The content-walk rules are
the next font step: a survey of shown glyphs the check can read.
