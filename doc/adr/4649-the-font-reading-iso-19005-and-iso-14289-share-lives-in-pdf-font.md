# 4649 — The font reading ISO 19005 and ISO 14289 share lives in `pdf-font`, beneath both checks

Session 2552. Status: **accepted**. Record 2551's left item 3; `doc/todo/81` step 3; ISO 14289-1
section 7.21; ISO 14289-2 section 8.4.5; ISO 19005-2 section 6.2.11; ISO 19005-4 section 6.2.10.

## Context

`pdf_model::pdfua::check` read no font rule, and 47 of the veraPDF corpus's PDF/UA inputs it
passed fail one of veraPDF's 7.21 or 8.4.5 rules. ISO 14289's font clauses repeat ISO 19005's
almost sentence for sentence, and `pdf-archive` (`table/fonts.rs`) already reads every one of them
for PDF/A. But `pdf-archive` depends on `pdf-model`, so the check cannot call it, and a second copy
of each reading in `pdf-model` is how two readings of one sentence drift.

## Decision

The reading moves down to `pdf_font::stated`, which both `pdf-archive` and `pdf-model` already
depend on, and which already owns what a font dictionary means (`descriptor_flags`, the predefined
`CMaps`' collections, the Adobe Glyph List). **What moves is the reading, not the verdict**: each
function answers what one font or `CMap` dictionary states, typed (`CidToGidMap`, `UseCMap`,
`TrueTypeEncoding`, `ToUnicodeOwed`), and each caller keeps its own population, its clause numbers,
its edges (the supplement direction, the exempt orderings) and its report.

Moved now: Table 116's predefined `CMaps`, the subtype, descendant, descriptor, program, symbolic
and base-encoding readers, the `CMap`'s and the `CIDFont`'s collections and their `Registry` and
`Ordering` agreement, the `CIDToGIDMap` a Type 2 `CIDFont` owes, an undefined `CMap` name,
`UseCMap`, the two write modes, a `TrueType` font's encoding and `Differences`, whether a font owes a
`ToUnicode` by its dictionary, and the values a `ToUnicode` may not map to. The archive's ten rules
over them now call `pdf_font::stated`; their findings' wording is unchanged, and
`pdf_archive::{cmap_is_predefined, owes_a_cid_to_gid_map}` re-export the moved functions.

Not moved: the rules bound by a content walk (embedding, `CharSet` and `CIDSet`, widths, `cmap`
subtables of a rendered program, the glyph-name exemption, `.notdef`). They read
`pdf-archive`'s survey, which is the archive's content interpreter; moving them means moving that
survey or giving `pdf-model` its own, and that is its own decision.

## Alternatives

- **A new crate** for the shared reading: one more workspace member for a module of a few hundred
  lines whose every input is a `pdf-font` concept.
- **`pdf-model` holding it**, `pdf-archive` calling down: `pdf-model`'s responsibility is the
  document model, and font dictionaries' meaning is already `pdf-font`'s.
- **Copying into `pdfua`**: the drift this decision exists to prevent.

## Consequences

`pdf-font` gains a module whose subject is conformance rather than drawing; its module comment says
why it is there. A rule read for both families changes in one place.
