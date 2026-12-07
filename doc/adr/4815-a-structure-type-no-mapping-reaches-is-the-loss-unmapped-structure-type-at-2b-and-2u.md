# 4815 — A structure type no mapping reaches is the loss `unmapped-structure-type` at 2b and 2u

Session 2576. Status: **accepted**, built in `pdf-transform` (`archive/lowering.rs`,
`Loss::UnmappedStructureType`, `archive::mod`'s file-header decision). Context: ADR 4718's third
decision, ADRs 4774, 4775, 4814; ISO 32000-2 §14.8.6.1 to §14.8.6.3 and Annex M; ISO 19005-2
sections 5.1, 6.7.3.3, 6.7.3.4; the owner's "elegant remedy first, else a stated loss" (`doc/todo/81`).

## Context

Two kinds of namespaced element in the PDF 2.0 samples reach no type ISO 32000-1 defines by any
mapping the file states: MathML's `math` (§14.8.6.3 requires the `math` type in the MathML
namespace, which no role map need map) and a PDF 2.0 type its namespace maps nowhere (`Q` and
`Title` in the census). A PDF 1.7 reader reads each in the default namespace as no standard type.

## Decision

1. **At 2b and 2u, the loss `unmapped-structure-type`.** ISO 19005-2 holds structure types to a
   requirement only at level A (section 6.7.3.4), and ISO 32000-1 reads an unmapped type as a
   non-standard one rather than forbidding it, so the file meets both. What is lost is the reading
   by a PDF 1.7 reader of what the producer's type means; the element, its `/S` and its `/NS` are
   kept, so a reader of PDF 2.0's namespaces still reads it. The file-header decision becomes
   `Authorised`/`Unauthorised` for that loss with the `file-header` rewrite, so nothing is written
   until it is authorised (`--authorise unmapped-structure-type`), and `past_iso_32000_1` names
   each type and its element count with the sentence the report prints.
2. **At 2a, refused by name**: section 6.7.3.4's mapping to the nearest functionally equivalent
   standard type cannot be met from the file, and which type MathML's `math` is nearest to is
   not this converter's choice. The refusal names the clause and says 2b, 2u and 4 admit the file.
3. **Nothing is chosen for the element**: no `/RoleMap` entry is invented. Where the file states a
   mapping, ADR 4814 writes it and no loss is asked.

## Rejected

- **Removing `/NS` from these elements**: a PDF 2.0 reader would then read `math` in the default
  namespace too, and nothing would read it as MathML.
- **Mapping `math` to `Formula`**: a reasonable reading, but one this program would be choosing;
  an operator's `role-map` remains the place for it.
