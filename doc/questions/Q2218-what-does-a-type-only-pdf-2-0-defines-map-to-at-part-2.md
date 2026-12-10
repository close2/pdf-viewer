# Q2218 — At part 2, what ISO 32000-1 type does a structure type only PDF 2.0 defines map to?

Asked by round 2717, 2026-12-10. **Not blocking**: the row stays a refusal until answered.

## The situation

ADR 5857 reads ISO 19005-2 section 6.7.3.4 as naming ISO 32000-1's 14.8.4 for its standard types,
so at part 2 the nine types ISO 32000-2 Annex M lists as "only defined in the standard structure
namespace for PDF 2.0" — `DocumentFragment`, `Aside`, `H7` and deeper, `Title`, `FENote`, `Sub`,
`Em`, `Strong`, `Artifact` — are non-standard and need a role map to an ISO 32000-1 type. The
converter writes the map the producer stated (`/RoleMapNS`, ADR 4814) and the one an operator's
`role-map` supplies (ADR 1990 section 6); with neither, it refuses with
`ROLE_MAP_NEEDS_A_JUDGEMENT` (pinned by `a_type_only_pdf_two_defines_and_nobody_mapped_stays_refused_at_part_two`).

No text decides a default. Annex M is informative and lists the types without a counterpart. ISO/TS
32005 clause 5 says how the two namespaces coexist in a PDF 2.0 file and states no mapping either
way. `Artifact` has no ISO 32000-1 counterpart at all: ISO 32000-2 14.8.2.2 makes it content that is
not real content, which ISO 32000-1 expresses only as marked content (`/Artifact` BMC/BDC, 14.8.2.2
of that edition), never as a structure element.

## The question

Should the converter carry a default role map for these types at part 2?

- **(a) No default.** The refusal stands; an operator answers in advance with `role-map`, as for
  any other non-standard type. Nothing is guessed.
- **(b) A default for the types whose ISO 32000-1 reading is the same element**, written by the
  converter as `/RoleMap` entries and reported: `H7`+ → `H6`, `Title` → `H1`, `FENote` → `Note`,
  `Em` and `Strong` → `Span`, `Sub` → `Span`, `Aside` → `Div`, `DocumentFragment` → `Div`; with
  `Artifact` still refused.
- **(c) As (b), and `Artifact` → `NonStruct`**, which keeps the element's children in the tree with
  no meaning of its own — at the cost of presenting content the producer called not-real as real.

**Recommended: (a).** Every pair in (b) is a judgement about what the producer's type meant, which
is the reason `ROLE_MAP_NEEDS_A_JUDGEMENT` exists; `Em` to `Span` loses the emphasis a reader of
the tree is told about, and `Title` to `H1` claims a heading level. (b) is the owner's to choose if
the loss is acceptable, and (c)'s `Artifact` is the one entry that changes what a reader is told is
content.
