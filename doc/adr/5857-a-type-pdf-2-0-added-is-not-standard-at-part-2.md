# 5857 — A structure type PDF 2.0 added is not standard at part 2

Session 2706. Status: **accepted**. Supersedes the second leniency of
`role_map_terminates_at_a_standard_type`'s comment (ADR 1990 section 7) for part 2 only.
Context: ISO 19005-2 section 6.7.3.4; ISO 32000-1 14.8.4; ISO 32000-2 Annex M; veraPDF rule
6.7.3.4-1 on `Rosen--Caring-Work` at 2a (an `/S /Artifact` element, no role map).

## The reading

Section 6.7.3.4 names its list of standard types by edition and clause: ISO 32000-1:2008's 14.8.4.
`Artifact`, like the other types `StandardType::since_pdf_2_0` names, is in no table of that clause.
The leniency accepted them at part 2 to avoid refusing a document over the base standard's edition,
but the clause chose the edition, and the tree holds it (`doc/md/ISO_32000-1_2008.md`). **Ours was
wrong.** Part 4 keeps the namespace reading unchanged.

## Decision

At part 2, a role whose standard type is not `defined_in(StandardNamespace::Pdf1_7)` is reported.

## Consequences

- Test: `a_type_pdf_2_0_added_is_not_standard_at_part_2`, failing before at part 2.
- For lane 4: a 2a conversion whose tree uses such a type needs a role map entry to a 32000-1 type;
  which type is nearest is the clause's own judgement, and for `Artifact` (content that is not real
  content, ISO 32000-2 14.8.2.2) no 32000-1 type is an equivalent — a question before it is a remedy.
- **Read against the converter (ADR 5887).** A tagged page whose element is `/Title` or `/Strong`
  is **refused** at 2a (`logical-structure/role-map-terminates-at-a-standard-type`: the converter
  does not guess a producer's type), and a configuration with `remedy = "supply"` and a role-map
  table is the route the refusal names. The refusal is consistent with the row; **lane 4** owes
  the answer only if a default role map for PDF 2.0's types is wanted, and `Artifact` stays a
  question.
