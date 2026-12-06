# 4753 — The PDF/UA check reads part 2's annotation rules

Session 2568. Status: **accepted**. ISO 14289-2 sections 8.9.1, 8.9.2.1 to 8.9.2.4, 8.9.4.2; ISO
32000-2 Table 167, Table 171, Table 357.

## Context

Record 2564 left part 2's annotation rules unread: `pdfua::annotations` read for part 2 only the
tab order (8.9.3.3) and a file attachment's `/AFRelationship` (8.9.2.4.10), and applied part 1
section 7.18.1's exemptions to part 2 as well. One corpus input veraPDF fails (`8.9.2.2-t01-fail-a`,
an invisible highlight filed under `Annot`) passed.

## Decision

`pdfua::annotation_semantics` reads, of every annotation of a part 2 file (`Unmet::AnnotationRule`):

| section | read |
|---|---|
| 8.9.1, 8.9.2.4.11, 8.9.2.4.15 | no `Sound`, `Movie` or `TrapNet`, the types Table 171 deprecates |
| 8.9.2.1 | no marked-content reference whose `/Stm` is one of the annotation's appearance streams |
| 8.9.2.2 | `Invisible`, or `NoView` without `ToggleNoView`: outside the tree, or under an `Artifact` element or below one |
| 8.9.2.4.13, 8.9.2.4.14 | the same of a widget of zero height and width, and of a printer's mark |
| 8.9.2.3, 8.9.2.4.16, 8.9.2.4.18 | a markup annotation, a projection, or a watermark in the tree and not an artifact is filed under `Annot` |
| 8.9.2.4.9 | no popup in the tree |
| 8.9.2.4.8, 8.9.2.4.19 | an ink, 3D or rich media annotation's `/Contents` is a non-empty string |
| 8.9.2.4.12 | a screen annotation has a `/Contents` key |
| 8.9.4.2 | an element's `/Alt` and the `/Contents` of the annotation it files are identical |

**Part 1's exemptions stay part 1's.** Part 1 section 7.18.1's first sentence exempts hidden
annotations, those outside the crop box, and popups. Part 2 has no such sentence, and its section
8.9.2.2 NOTE says the `Hidden` flag does not by itself make an annotation an artifact. So part 2 reads
every annotation, popups included.

**A description is text, and an entry is a key** (ADR 4733's reading). An ink annotation's "Contents
entry describing the author's intent" and the "alternate descriptions" of 3D and rich media annotations
are refused when the string is empty. A screen annotation's "Contents entry" is met by the key alone.
veraPDF reads all three as asking for the key.

**A free text annotation's `/Contents` is not read under 8.9.4.2.** It is the text the annotation
displays (§12.5.6.6, and section 8.9.2.3 NOTE 2), not an alternative description. veraPDF reads it.

**Not read**:
- 8.9.2.3's "textually equivalent" `/RC` and `/Contents`, because the part does not define how rich
  text compares with plain text;
- 8.9.2.4.2's contiguous link content and 8.9.2.4.17's "single logical redaction", which are
  judgements about meaning;
- 8.9.2.4.7's stamp, which needs `/Contents` only where `/Name` "is insufficient". An absent `/Name`
  is Table 184's `Draft`. veraPDF requires one of the two keys.

## Consequences

`8.9.2.2-t01-fail-a` now fails. No corpus input veraPDF passes is newly refused. The viewer's save
and `attachments --to-page` file a markup annotation under `Annot` (`pdfua::filing`), which is what
8.9.2.3 asks.
