# 4610 — An unordered array of one item is restated as the ordered array its schema defines

Session 2547. Status: **accepted**, built. Context: ISO 19005-2 section 6.6.2.3.1; ISO 16684-1
section 7.7; `doc/pdf-a-conversion-limits.md` section 3.9; `doc/questions/A48`; ADR 4581; the
owner's "elegant remedy first, else a stated loss".

## Context

The PDF/UA corpus gate refused 142 to 145 of 246 inputs at each PDF/A-2 level. The largest class
that was ours rather than the input's was `metadata/properties-use-known-schemas` (67 inputs at
each level): 118 of the 526 samples state `dc:creator`, which the Dublin Core schema defines as an
ordered array, as an `rdf:Bag`, and every one of the 204 such arrays holds one item. Section 3.9
closed "correct the value" because a corrected value is one the converter invents, and left only
the removal, an authorised loss.

## Decision

An unordered array of one item, where the schema defines an ordered array, is the same value: one
item has one order. `pdf_model::xmp::one_item_bag_as_seq` renames the array's element in its start
and close tags and changes no other byte; `prepare_properties` restates each misused property it
can and keeps a restatement only where the property is then inside its schema, and cuts what is
left. Where nothing is left, the row is `Decision::Mechanical(Rewrite::OneItemArrayOrdered)`,
which needs no authorisation, and the rewrite is neutral to ISO 14289. An array of two or more is
not restated, because ordering it would state an order its producer did not write.

## Result

At 2b, 142 refusals of 246 became 99 of 243 (the check's wider reading, ADR 4609, changed which
inputs are walked); this class fell from 67 to 15, of which four are `stEvt:changed` and
`stRef:originalDocumentID` (fields the 2005 edition does not define, ADR 2295) and eleven are dates
written `+0100` beside an extended-format time, which ADR 1013's grammar refuses.
