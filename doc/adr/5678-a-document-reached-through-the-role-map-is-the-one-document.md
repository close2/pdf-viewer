# 5678 — A `Document` reached through the role map is the one `Document`

Session 2684. Status: **accepted**. Context: ADR 5649's open case; ISO 32000-2 §14.7.3,
§14.8.6.1, §14.8.6.2, Annex L Table L.2.

## Context

ADR 5649 puts the preserved page's `Part` inside the root's one child where that child's `/S` is
`Document`, and said a `Document` reached only through a role map was not recognised. §14.7.3 maps
a type "to its corresponding name in the role map, if there is one, even if the original name is
one of the standard types", so the literal name answers both ways wrongly: a producer's `/Doc`
mapped to `Document` is the one `Document`, and a `/Document` the map sends to `Sect` is not.

## Decision

`tagged::the_one_document` asks `pdf_model::structure::Tree::standard_role` and accepts
`StandardType::Document`, and only where the mapping ends in the namespace the element states — PDF
2.0's where it states that, the default PDF 1.7 one where it states that or none — because the
`Part` takes the element's own `/NS`. An element whose mapping crosses into another namespace (a
foreign `/RoleMapNS` ending in PDF 2.0's) is not recognised and the root takes the `Part`: a `Part`
in the element's namespace would be a type that namespace need not define, and one in the
namespace the mapping ends in needs a namespace object this edit does not write.

## Consequences

`tagged::tests::a_root_of_one_document_keeps_it_alone_and_the_part_goes_inside` adds `/Doc` mapped
to `Document` (inside), `/Document` mapped to `Sect` and a foreign `/Doc` ending in PDF 2.0's
`Document` (the root, both).
