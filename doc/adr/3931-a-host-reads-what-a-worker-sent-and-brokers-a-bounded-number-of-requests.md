# 3931 — A host reads what a worker sent, and brokers a bounded number of requests

Session 2310. Status: **accepted and built**. Code: `confined-transport`'s `host.rs`
(`read_payload`, `next_header`, `answer_a_resource_request`) and `frame.rs`
(`MAX_RESOURCE_REQUESTS`); `tools/stream-witness`'s `CLAIM` and `ASK` requests. Tests:
`tools/stream-witness/tests/host_frames.rs`. Review 2307's findings S02 and S03.

**Amended by ADR 4088 (session 2413): decision 2's count is kept over the worker's whole life, not per frame waited for.**

## Context

Across a confined worker's pipe the adversary is the worker: a document may have subverted it, so a
length or a count it states is a claim.

- **S02.** `Host::read_payload` reserved and zero-filled a buffer of the length a frame's header
  claims, up to `MAX_MESSAGE` (2 GiB), before any payload byte had arrived. A worker that wrote nine
  header bytes, sixteen more, and exited made its host's peak resident set grow by 2 096 788 KiB
  (measured by the test below before the change). Every `Host::exchange` and `Host::receive` caller
  — the confined viewer, the script worker's client, the transform broker — read through it.
- **S03.** Before the frame it waits for, the host answers every resource request a worker sends,
  with no count, and each one reaches the broker, which for fonts reads a machine font file from
  disk and copies a face out of it (`pdf_font::provider::open_a_face`, up to `MAX_RESOURCE`).

## Decision

1. **A payload grows as its bytes arrive.** Each step reserves and fills at most what has already
   arrived, and at least 64 KiB, so what the host holds for a frame is at most twice what the worker
   sent plus one step. The claim is still bounded by `MAX_MESSAGE` in `frame::parse_header`; an
   allocation that fails mid-frame still reads the rest past and returns `NoRoom`, keeping the pipe
   in step. The cost is one copy at each doubling — a little under one more pass over a large frame
   than an exact reservation made — which the turn and launch gates price.
2. **At most `MAX_RESOURCE_REQUESTS` (4 096) requests reach the broker per frame waited for.** Past
   it, each request is still read (or read past) and answered with nothing offered, which the worker
   reads as a machine without that face and draws the page without it — the same answer a host with
   no broker gives. An honest worker asks once per distinct description for its whole life, because
   `pdf_font::provider` keeps every answer it was given, and a page names a few dozen fonts.

**No memo in the broker.** Review 2307 suggested the broker memoise its answers too. The count
already bounds the work, and a memo would hold faces of up to 256 MiB each in the host for the
worker's life to save reads an honest worker never repeats.

**No deadline on the read.** `Host::read_exactly` keeps having none: what a host holds instead is a
`Canceller`, whose kill closes the pipe and ends the read (the comment on `read_exactly`, ADR 0241).
A worker that claims a length and stalls now costs its host one step of memory and a thread that
the person's stop ends, which is what a worker that stalls without claiming anything always cost.
