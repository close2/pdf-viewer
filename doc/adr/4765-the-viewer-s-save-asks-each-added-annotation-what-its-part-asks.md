# 4765 — The viewer's save asks each added annotation what its part asks

Session 2570. Status: **accepted**. ISO 14289-1 sections 7.18.1, 7.18.2, 7.18.5 and 7.18.8; ISO
14289-2 sections 8.9.1, 8.9.2.2, 8.9.2.4.8 to 8.9.2.4.19; ADR 4346.

## Context

The viewer's save named `Unshown::AnnotationUndescribed` only where an added annotation had no
`/Contents` key. An ink annotation brought in by an FDF file with `/Contents ()` kept a part 2 claim
that section 8.9.2.4.8 refuses ("A Contents entry describing the author’s intent shall be
provided"), and which `pdfua::check` refuses (ADR 4753). ADR 4346 says no writer keeps a claim it did
not show it kept.

Checking every annotation the viewer can add found three more: the save filed every addition into
the structure tree, popups and annotations part 2 makes artifacts among them (8.9.2.4.9, 8.9.2.2);
an imported `Sound` annotation, which part 2 section 8.9.1 does not permit, kept the claim; and a
file attachment whose file specification has no `/AFRelationship` (8.9.2.4.10) kept it too. The
viewer adds highlights, underlines, strike-outs, squiggles, free text and notes itself, and through
an FDF or XFDF import any type Table 246 admits — every type except `Link`, `Movie`, `Widget`,
`PrinterMark`, `Screen` and `TrapNet`.

## Decision

`pdfua::annotation_semantics::contents_unmet` is the one reading of sections 8.9.2.4.8, 8.9.2.4.12
and 8.9.2.4.19 that both the check and the save ask. The save reads the claimed part: part 1 asks
only for 7.18.1's key, and for a link 7.18.5's non-empty description; any other part is read as part
2, which asks more, so a claim this program cannot name is not kept by the weaker reading. Part 1
7.18.1's exemptions (popup, hidden flag) and 7.18.8's printer's mark ask for no description.

The save does not file a popup or a printer's mark into the tree under either part, and under part 2
it does not file an annotation whose flags make it an artifact or a widget of zero size. Section
8.9.2.2 allows an artifact to "not be present in the structure tree", so leaving it out adds nothing
and keeps a claim the file meets.

A type the part does not permit (`TrapNet` in part 1; `Sound`, `Movie` and `TrapNet` in part 2), and
under part 2 a file attachment whose file specification has no `/AFRelationship`, is named by the new
`Unshown::AnnotationTypeRefused`.

## Consequences

The save now removes the claim in fewer cases: an imported note with its popup is no longer refused
because of the popup. It removes it in more cases too, but only ones the check refuses. The viewer's
own attach writes no `/AFRelationship`, so attaching a file to a page of a part 2 document now
removes the claim. Writing one is a separate decision.
