# 4687 — The PDF/UA check reads what the page shows

Session 2557. Status: **accepted**. ADRs 4685, 4686, 4650; ISO 14289-1 sections 7.1, 7.21.4.1, 7.21.4.2,
7.21.5, 7.21.8; ISO 14289-2 sections 8.2.2, 8.3.1, 8.4.5.5.1, 8.4.5.6, 8.4.5.9; ISO 32000-1:2008
14.8.2.2.2; ISO 32000-2 §14.8.2.2.

## Context

Record 2552 left the rules a content walk decides; veraPDF failed 95 corpus inputs our check passed.

## Decision

`pdfua::content` reads `content::survey` of every page:

| rule | part 1 | part 2 | read |
|---|---|---|---|
| a mark in no tagged and no `Artifact` sequence | 7.1 with ISO 32000-1 14.8.2.2.2's "shall be explicitly distinguished" | 8.3.1, which makes ISO 32000-2's "should" a "shall" | `ContentUnmarked` |
| a mark in both | 7.1, "Artifacts … shall not be tagged" | 8.2.2 with §14.8.2.2.1: artifacts enter the tree only as `Artifact` elements | `ArtifactTagged` |
| a font rendered (any mode but 3) with no program | 7.21.4.1 | 8.4.5.5.1 | `NotEmbedded` |
| a rendered code its program defines no glyph for | 7.21.4.1 | 8.4.5.5.1 | `GlyphUndefined` |
| a rendered code whose widths disagree | 7.21.5 | 8.4.5.6 | `Widths` |
| a code referencing `.notdef`, any mode | 7.21.8 | 8.4.5.9 | `Notdef` |
| `/CharSet`, `/CIDSet` omit or add | 7.21.4.2 | not asked: 8.4.5.5.2 states neither | `CharSet`, `CidSet` |

A sequence is *tagged* where its `/MCID` is one the parent tree of the stream it is in claims
(§14.7.5.4): an identifier no structure element holds puts nothing in the tree, so what it encloses
is neither tagged nor, unless an `Artifact` sequence encloses it, an artifact. One sequence tagged
`Artifact` that states an `/MCID` the tree claims is the tree's — §14.7.5.2 makes it a content item of
the element that claims it, and that element's type says what it is (`PDFUA-Ref-2-03_AcademicAbstract`
writes `/Artifact <</MCID 0>> BDC` under an `Artifact` element its role map sends to `P`); only two
sequences, one inside the other, make a mark both. All are "shall". Only page content and the forms it draws are judged for standing; an annotation's
appearance is its annotation's, tagged by object reference (part 2 section 8.3.1 excepts annotations by
name). Fonts merge over pages; each rule reports its first code, once per font. Part 2's vertical metrics
(8.4.5.6's second paragraph) are not read.
