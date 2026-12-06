# 4775 — Structure namespaces a PDF 1.7 reader reads alike are kept at PDF/A-2

Session 2571. Status: **accepted**, built in `pdf-transform` (`archive/lowering.rs`,
`read_otherwise`). Context: ADR 4718's second decision; ADRs 4773, 4774; ISO 32000-2 §14.7.3,
§14.8.6.1, §14.8.6.2 and Annex M; ISO/TS 32005 clauses 5.2 to 5.4; ISO 19005-2 section 5.1.

## Decision

1. **The keys stay.** `/Namespaces` in the structure tree root and `/NS` on an element are keys
   ISO 32000-1 does not define and does not forbid, so the output keeps them and the report lists
   them as kept.
2. **What is checked is the reading.** A PDF 1.7 reader reads every element's `/S` in the default
   namespace through `/RoleMap` (§14.8.6.1's default is the PDF 1.7 namespace). For every element
   stating `/NS`, that reading — `Tree::mapped_role` of the element with its `/NS` taken away — is
   compared with the stated one, `Tree::mapped_role` of the element as written, which follows its
   namespace's `/RoleMapNS`. They agree where both end at one standard type and the PDF 1.7
   namespace defines it. ISO/TS 32005 clause 5.3's types common to both namespaces agree by
   construction; a type the PDF 2.0 namespace alone defines (Annex M's list) agrees only where the
   document's own `/RoleMapNS` maps it to a PDF 1.7 type and its `/RoleMap` states the same, so
   every reading is one the producer wrote.
3. **An element that does not agree is named**, by its stated type and count, and the lowering is
   refused: ADR 4718's third decision (a named loss at 2b and 2u, a refusal at 2a) is not built,
   and writing a `/RoleMapNS` mapping into `/RoleMap` where the producer stated only the former is
   not built either.
4. **A structure tree past `Tree::walk`'s bound** cannot be vouched for, and refuses as a stopped
   survey does.

## Evidence

The 136 PDF/UA samples holding namespaces: every element of the 51 converted pass samples reads
alike. What stays refused across all 138: `math` (MathML) in four reports and `Q` in two, ADR 4718's
two unmapped types; `P` in one fail sample whose role map takes the PDF 1.7 reading elsewhere.

## Rejected

- **Removing the namespace keys**: nothing in ISO 32000-1 asks it, and a PDF 2.0 reader of the
  output would then read every element in the default namespace, which for an element in the PDF
  2.0 namespace is a different schema (§14.8.6.1) — a change the keys' presence avoids.
