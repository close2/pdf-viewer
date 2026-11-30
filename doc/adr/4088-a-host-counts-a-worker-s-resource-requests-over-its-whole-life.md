# 4088 — A host counts a worker's resource requests over its whole life

Session 2413. Status: **accepted and built**. Code: `confined-transport`'s `host.rs`
(`Host::requests_brokered`, `next_header`) and `frame.rs` (`MAX_RESOURCE_REQUESTS`). Test:
`tools/stream-witness/tests/host_frames.rs`'s
`resource_requests_are_counted_over_the_worker_s_life`. Amends ADR 3931's decision 2; review 2391's
finding Y11.

## Context

ADR 3931 bounded the resource requests a host hands its broker at `MAX_RESOURCE_REQUESTS` (4 096)
"per frame waited for". The count was a local of `next_header`, so it started again at every
exchange and at every frame of a `Host::stream`. Each request the broker answers reads a machine
font file from disk and copies a face out of it (`pdf_font::provider::open_a_face`, up to
`MAX_RESOURCE`, 256 MiB), so one wait still allowed 4 096 whole font reads, and a worker's life
allowed any number of them.

## Decision

**The count is the host's, kept on `Host` for the worker's whole life**: at most
`MAX_RESOURCE_REQUESTS` requests reach the broker from one worker, however many exchanges and
frames that life holds.

**Sized from ADR 3931's own argument.** An honest worker asks once per distinct description for its
whole life, because `pdf_font::provider` keeps every answer it was given. A description is a family,
a style and the characters wanted, so a document names more of them than a page does — but 4 096 is
a hundred pages each naming forty distinct unembedded descriptions, past what a document asks of a
machine whose fonts it did not embed. The number is unchanged; what it bounds is now the life.

**What a worker past it gets.** Every later request is still read, or read past, and answered with
nothing offered — the answer a host with no broker gives. The worker reads it as a machine without
that face, and its text is drawn from the compiled-in faces (`pdf_font::standard`), so the page is
still drawn. Nothing is refused and the pipe stays in step.

## Cost

A worker whose honest document names more than 4 096 distinct descriptions draws the rest from the
compiled-in faces rather than from the machine's, for as long as that worker lives. The count is
not measured against the corpus; the bound is the argument above, and a document that meets it is
the evidence that would reopen this decision.
