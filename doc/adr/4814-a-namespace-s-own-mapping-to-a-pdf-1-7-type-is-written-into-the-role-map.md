# 4814 — A namespace's own mapping to a PDF 1.7 type is written into the role map

Session 2576. Status: **accepted**, built in `pdf-transform` (`archive/lowering.rs`'s `Readings`,
`Rewrite::RoleMapFromNamespaces`, `rewrite/catalogue.rs`'s `state_the_namespace_roles`). Context: ADR
4718's second decision and ADR 4775's third point; ISO 32000-2 §14.7.3, §14.7.4.2, §14.8.6.1,
§14.8.6.2 and Annex M; ISO 19005-2 sections 5.1, 6.7.3.3 and 6.7.3.4; `archive/roles.rs` (ADR 1990).

## Context

A PDF 2.0 source lowered to `%PDF-1.7` keeps `/Namespaces` and `/NS` (ADR 4775), and a PDF 1.7
reader reads each element's `/S` in the default namespace through `/RoleMap` (§14.8.6.1). Where a
type only PDF 2.0 defines (`Title`) or a custom namespace's type is mapped by its namespace's
`/RoleMapNS` to a type ISO 32000-1 defines, and `/RoleMap` does not state the same, the PDF 1.7
reader reaches no standard type although the producer stated one. Five of the 138 PDF 2.0 samples
carry a `/RoleMapNS`.

## Decision

1. **The producer's mapping is restated where a PDF 1.7 reader looks.** For every namespaced element
   whose stated reading (`Tree::mapped_role`, through `/RoleMapNS`) ends at a standard type the PDF
   1.7 namespace defines and whose PDF 1.7 reading ends at none, `/RoleMap` gains `/S` → that
   type's name. Every entry the producer wrote stays (`roles::extended`), and the entry is written
   into the root's `/RoleMap`, or the map the root names by reference, as the operator's
   `role-map` entries are.
2. **Only where the entry changes no other element's reading.** It is not written where an element
   stating no namespace has the same `/S` (its reading is `/RoleMap`'s and would move), where the
   map already names that type as a key or as a target (the producer's own entry would be replaced,
   or another type's chain would end elsewhere), where elements of that `/S` in different
   namespaces map to different types, or where the root is not an object of its own or its map is
   neither a dictionary nor a reference to one. The element is then unmapped, ADR 4815's loss.
3. **A PDF 1.7 reading that ends at another standard type stays refused**: an entry cannot change it
   (a standard type is not remapped, §14.7.3), and writing the file would have a PDF 1.7 reader read
   a type its producer did not state.
4. **No loss is asked** for the entry: it is a mechanical restatement, counted per entry in the
   report and listed in `past_iso_32000_1` with the element count.

## Why this is the elegant remedy

ISO 19005-2 section 6.7.3.4 asks, at level A, that every non-standard type be mapped in the role map
to the nearest functionally equivalent standard type; the producer already said which in its
namespace, and §14.8.6.2 makes that the element's reading. Restating it in `/RoleMap` invents
nothing, and at 2b and 2u it keeps a PDF 1.7 reader's reading of the element where the alternative
was ADR 4815's loss.
