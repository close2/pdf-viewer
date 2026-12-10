# 6057 — `privatise` decides reachability once and copies each reaching object once

Session 2731. Status: **accepted** and **built**. Context: ISO 32000-2 §12.5.6.23; CLAUDE.md
principle 3; A834; review 2500 finding W06. Code: `crates/pdf-transform/src/redact.rs`
(`privatise`, `Privatising`, `reaching`, `references_in`). Tests: `pdf-transform`
`tests/hostile_redaction.rs` `a_graph_whose_paths_multiply_is_copied_once_an_object`,
`a_deep_shared_chain_carries_no_original_into_the_redacted_page`.

## Context

`privatise` asked `reaches` of every reference, and `reaches` kept only the current path, so a DAG
of arrays each naming the next twice took 2^30 paths, and each path was copied into the output.
And `reaches` answered "nothing" at `MAX_DEPTH` nesting levels (about thirteen forms nested
through `/Resources /XObject`), so the shared original was carried into the redacted page's
closure — the direction A834 forbids. Plant on the old code: twelve levels of arrays wrote
925 KB, sixteen aborted past the 256 MiB counted ceiling (deeper, the depth bound answered
"nothing" and shared the original instead); a chain of twenty forms left object 27, holding the
innermost form's original content, in page 1's closure.

## Decision

1. **One forward walk, one walk back.** `reaching` enters each object the carried value reaches
   once, records who names whom, and walks back from the replaced objects it met. It is linear in
   the objects and references and has no depth at which it answers "nothing"; the file's own
   object count is its bound, so no new one is named.
2. **Each reaching object is copied once.** Its output slot is reserved before its value is
   carried, so every path, and a cycle, names the one copy. `MAX_DEPTH` now counts references
   followed, and past it a value is dropped, never carried by reference.

## Consequences

`overlay::reaches` keeps its own bounded, answer-true walk; it asks a different question once
per overlay.
