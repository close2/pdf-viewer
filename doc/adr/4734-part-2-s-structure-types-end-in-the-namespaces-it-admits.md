# 4734 — Part 2's structure types end in the namespaces it admits

Session 2564. Status: **accepted**. ISO 14289-2 section 8.2.4; ISO 32000-2 §14.7.3, §14.8.6.

## Context

Record 2557 left nine part 2 inputs under veraPDF's 8.2.4 rules. Section 8.2.4 states four
requirements a structure tree decides alone.

## Decision

`pdfua::namespaces` walks part 2's tree and reports each breach once (`Unmet::StructureType`):

1. "All structure elements shall belong to, or be role mapped to, at least one of" PDF 1.7's, PDF
   2.0's and `MathML`'s namespaces: an element whose map ends at a name its namespace does not
   define, in another namespace, or in a circle with no standard type.
2. "A structure element with no explicit namespace … shall have, after any role mapping, a
   structure type matching one of the unique PDF 1.7 element types": an element stating no
   namespace that ends at a type only PDF 2.0 defines. `Tree::standard_role` still reads such a
   type as PDF 2.0's (ADR 2014); that is how a reader treats the file, and this is what the part
   asks of it. No corpus input breaches it.
3. "Within a given explicitly provided namespace, structure types shall not be role mapped to other
   structure types in the same namespace", read along the chain because "such role mapping may be
   transitive": `Tree::role_steps` gives the chain, and a type in an explicit namespace that the
   maps take to a different type of that namespace breaches it.

The last paragraph's containment rules (ISO/TS 32005 clause 7, Annex L) are not read here.

**A circle is read by where it ends.** §14.7.3 NOTE 2: "circular chains of association are explicitly
permitted", and section 8.2.4 names no circularity. `8.2.4-t02-fail-a` maps `LI` to `LI` — a type
mapped to itself, not to "other structure types" — and ends at the standard `LI`, so it stays, a
disagreement with veraPDF's rule 8.2.4-2 ("A circular mapping shall not exist") recorded against the
clause. The other two circular inputs leave by requirement 1.
