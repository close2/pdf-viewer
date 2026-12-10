# 6197 — An array of one simple item is restated as its item where the schema defines a simple value

Session 2749. Status: **accepted**, built. Context: ISO 19005-2 section 6.6.2.3.1; ISO 16684-1
sections 6.2 and 7.5; `doc/questions/Q2229` and its answer `A2229`; ADRs 4610, 6029, 6077; round
record 2728.

## Context

Round 2728 found the largest shape left in `metadata/properties-use-known-schemas` to be a property
whose schema defines a simple value, stated as an array of one item: old Acrobat packets write
`<xapMM:VersionID><rdf:Seq><rdf:li>1</rdf:li></rdf:Seq></xapMM:VersionID>`. No held clause makes
the two forms one value, so Q2229 asked the owner, recommending the refusal stay. The owner answered
yes: unwrap an array of exactly one simple item, keep refusing empty and multi-item arrays and the
inverse shape.

## Decision

`prepare::metadata::one_item_as_its_item` restates a misused property whose one statement is an
`rdf:Seq`, `rdf:Bag` or `rdf:Alt` of exactly one simple item (an `rdf:Alt` item only where it
states no language), after the array-to-array restatements and before the date and spelling ones.
`pdf_model::xmp::remove` takes the statement out by span and `pdf_model::xmp::supplement` states
the property again, with the item's text, under the prefix the packet spelled it with. The
restatement is kept only where the read-back puts the property inside its schema, which is what
"where the schema defines a simple value" means here. A row whose every misused property was
restated is `Decision::Mechanical(Rewrite::OneItemArrayAsItsItem)` (`one-item-array-as-its-item`),
and the report's restated properties keep the producer's value.

**Moved, not rewritten in place.** The property leaves its description and is stated in one of its
own. ISO 16684-1 gives a description's properties and their grouping no meaning, so nothing the
packet says changes; the cost is that the packet's bytes around the property are not the
producer's order. A span writer in `pdf-model` would keep the place, and is not worth a second
crate's gates for a position nothing reads.

**Still refused, the loss standing:** an empty array and an array of two or more (no single value
to become), a property stated twice, and text where the schema defines an array or a language
alternative (it would state a count or an `x-default` the producer never wrote, ADR 6029).

## Consequences

- `a_version_stated_as_an_array_of_one_is_restated_as_its_item_and_nothing_is_lost` failed first as
  `Unauthorised`, with the variant wired and the restatement absent.
- Sources moved, of round 2728's 463, each output passed by this tree's read-back and veraPDF: round record 2749.
