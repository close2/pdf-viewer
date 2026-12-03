# 4352 — An `Artifact` element's descendants are not published to an assistive technology

Session 2508. Status: **accepted**. Context: review 2481 finding A01; ADR 2028 (`Private`'s
subtree withheld); ISO 32000-2 §14.8.4.8.7 Table 375 and §14.8.2.2.1.

Table 375's `Artifact`: "A processor of tagged PDF should normally ignore any content items and
structure elements that are direct or indirect descendants of an Artifact structure element".
§14.8.2.2.1 says artifacts in the structure tree "shall not be considered real content". Only the
`Artifact` node itself was silenced. Its children were published with their labels and runs, and
because the adapter's filter lifts a `GenericContainer`'s children into its parent, Table 375's own
example (line numbers) was read in the flow of the text.

**Decision.** `viewer_accessibility::tree::silences_below` names an `Artifact` element.
`elements` publishes no child of one, which leaves its whole subtree out. `spoken_headers` treats one
like a substituted node, so nothing under it is said in a header cell's name. The element itself is
still published, with Table 385's sentence in its description.

**Why here and not in `viewer_core`'s walk.** The finding preferred the walk, where `Private` is
withheld. But the walk's answer is the structure the document states. Its places are what the
`Artifact`'s own bounds are made of, and other readers of that answer (selection, export) are not
bound by Table 375's "should normally ignore", which is about what is *consumed* as content. What is
spoken is this tree's decision, so the rule is here. `Private` stays withheld in the walk, because
ISO 32000-1 Table 333 says it "shall not be interpreted or exported".

**Evidence.** `tests/tree.rs`: `an_artifact_elements_descendants_are_not_published` and
`a_header_cells_spoken_name_leaves_out_an_artifact_below_it`. Both failed on main ("12" published
twice; "Sydney *").

**Cost.** One more match per published node.
