# 4609 — The PDF/UA check reads the language, part 1's generic headings and attached files' names

Session 2547. Status: **accepted**, built. Context: ISO 14289-1 sections 7.2, 7.4.4 and 7.11; ISO
14289-2 section 8.4.4; ISO 32000-1 and ISO 32000-2 §14.9.2; ADRs 4581, 4582; `CLAUDE.md` principle 5.

## Context

The corpus gate (ADR 4581) printed 209 inputs veraPDF 1.30.3 fails and `pdfua::check` passed, every
one a veraPDF corpus `fail` file. Grouped by the rule veraPDF names, the largest groups were the
language of text (7.2-2, 7.2-29, 7.2-34 and 7.2-21 to 7.2-33 in part 1; 8.4.4-1 and 8.4.4-2 in part
2), then fonts, then the nesting of table, list and contents elements, then 7.4.4 and 7.11.

## Decision

1. **Language** (`pdfua::language`). Part 1 section 7.2 asks natural language to be declared as
   §14.9.2 describes; part 2 section 8.4.4 asks the language of all text to be specified, the
   catalog's `/Lang` non-empty, and every `/Lang` to resolve to a specific language. So: every
   `/Lang` on the catalog, a structure element or a page's `/Properties` list is a language
   identifier — for part 1 RFC 3066's grammar, which ISO 32000-1 section 14.9.2 names, and for part 2 BCP
   47's, which ISO 32000-2 §14.9.2.2 names, the empty string admitted in part 1 only; part 2's
   catalog states one; and where the catalog states no usable default, `dc:title`, outline titles,
   annotation `/Contents`, field `/TU` and an element's `/Alt`, `/ActualText` and `/E` each declare
   their own, by an escape at their start, a named-language alternative, or a `/Lang` on the
   annotation, its element or an ancestor (the reading veraPDF makes of a language being determined).
2. **Part 1 section 7.4.4**: each node holds at most one child `H`. Its sentence that a document be
   strongly or weakly structured and not both is **not** read as forbidding a document to use both `H` and `Hn`,
   because the same section lets a strongly structured document use numbered headings; veraPDF's
   7.4.4-2 and 7.4.4-3 read that, and the four inputs they fail stay disagreements by verdict.
3. **Part 1 section 7.11** names file attachment annotations beside `/EmbeddedFiles`, so their
   specifications with `/EF` state `/F` and `/UF` too. The clause asks the keys to be contained;
   veraPDF's 7.11-1 also refuses an empty value, and its two remaining inputs stay by verdict.
4. **Part 2 language tags**: veraPDF applies RFC 3066's pattern to part 2 as well, so its 8.4.4-t02
   `pass` files with `/Lang (p)` and `(p-pt)` pass there and fail here. BCP 47 has no one-letter
   language subtag; the clause decides, and the three stay as disagreements printed by the walk.

## What remains

Of the 209, 47 left the list and none joined it; 162 remain (the record names the families). The
font rules (47 inputs) are dictionary and program rules the archive's PDF/A rows already judge, in
`pdf-archive`, which `pdf-model` cannot call; the nesting rules (35) are ISO 32000-1 §14.8.4's
tables read as constraints, several of them `should`; the rest are groups of one to eleven. Each is
a rule a writer of ours could break only by moving content, which a writer names as an `Unshown`.
