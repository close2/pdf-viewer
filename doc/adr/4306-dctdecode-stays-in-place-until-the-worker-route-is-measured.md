# 4306 — `DCTDecode` stays in place until the worker's route is measured

Session 2465. Status: **accepted**. Context: the owner's `doc/questions/A1609`; ADRs 4283 (the
in-place route and the turn readings that kept it), 4303 (threads in the decoder worker), 4304 (the
region), 1969 (an A/B in one hold); `CLAUDE.md` principle 2 ("A regression fails the gate").

## Context

A1609 owes a measurement before the switch: `issue12841_reduced.pdf` and `22060_A1_01_Plans.pdf`
(and every DCT page of the turn walk) A/B against main, alternated, six runs in one clock hold. If
both stay inside their bands, `pdf-model` calls `pdf_sandbox::decode`. If not, the in-place route
stays and the cost is named.

## The readings

None were taken. The two arms were built as release exports: A from main's sources, B from this tree
with `pdf-model`'s one call switched. Six walks over the five JPEG rows of
`doc/checks/turn-path.toml` were queued under `tools/bounded.sh --lock --clock` at 20:16. That hold
was still queued at the round's wall, behind another lane's clock hold. Its release build had been
running for over an hour. The load fell from 117 at the round's start to between 6 and 17 while it
waited.

## Decision

1. **`pdf-model` keeps `pdf_sandbox::jpeg::decode_in_place`.** A switch with no reading is the
   assumption principle 2 forbids. `zune-jpeg`'s row stays in the document process's group, and
   `unsafe_dependencies.rs` keeps its converse.
2. **The constructions stay built.** The worker decodes in bands on its own threads and answers
   through a region. Every decode the worker does today, JBIG2, JPEG 2000, CCITT and the encoder,
   goes through the socket pair and the new profile, and the suites pass on them.
3. **What is owed is `doc/questions/Q1614`.** It holds the prepared A/B and one cost the
   construction does not remove. A page of several JPEGs with no restart interval queues them
   through one worker, each decoded whole. In the worker every frame is in fact decoded alone, so
   the row cut could apply to all of them.

## Consequences

`walks_on_own_threads::a_par_iter_walk_stacks_documents_on_a_waiting_thread` (`pdf-model`) is a
witness of the in-place route's wait inside the pool. With the call switched, it failed, because no
decode waited on the pool any more. Whoever switches the call owes that test a new subject.
