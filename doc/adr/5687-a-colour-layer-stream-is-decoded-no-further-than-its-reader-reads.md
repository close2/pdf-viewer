# 5687 — A colour-layer stream is decoded no further than its reader reads

Session 2685. Status: **accepted** and **built**. Context: ISO 32000-2 §7.3.8.2, §7.10.2, §7.10.5,
§8.6.5.5, CLAUDE.md principle 3; review 2495 finding L03 (2493-Y04 is the same shape for images and
is not taken here). Code: `crates/pdf-syntax/src/document/decoding.rs` (`Document::decoded_within`,
`Document::decoded_prefix`), `crates/pdf-colour/src/function.rs` (`parse_sampled`,
`parse_postscript`, `MAX_PROGRAM_BYTES`), `crates/pdf-colour/src/colour/parsing.rs` (the `ICCBased`
arm). Tests: `pdf-model` `tests/hostile_functions.rs`'s
`a_sample_stream_is_decoded_only_as_far_as_its_array`,
`a_profile_stream_is_decoded_no_further_than_the_largest_profile` and
`a_program_stream_past_its_bound_is_refused_before_it_is_inflated`.

## Context

The three colour-layer readers decoded their stream whole, up to the document's `max_stream_len`
(1 GiB), and only then asked their own bound: a profile's 16 MiB, a type 0 table's size, a type 4
program's instruction count. The decoded-stream memo keeps nothing that large, so every reference
inflated again. With ADR 5686's tree that was 4095 GiB of inflation in one parse, at a memory peak
no gate sees.

## Decision

1. **pdf-syntax answers a decode under a caller's bound.** `decoded_within(stream, most)` is the
   ordinary decode under `min(most, max_stream_len)`, refusing past it with `TooLarge`, uncharged to
   the document's refused-decode allowance. `decoded_prefix(stream, most)` answers the first `most`
   bytes: the whole decode where it fits, and past it a window (`Pump`) run until `most` bytes come
   out, the rest never decoded; a chain no window runs (a predictor) keeps `TooLarge`.
2. **A type 0 table is read by prefix**, to the bytes its array fills. §7.10.2 sets a floor ("long
   enough to contain the entire sample array") and no ceiling, so trailing bytes are valid and
   unread; refusing them would refuse a valid function.
3. **A profile is decoded within `MAX_PROFILE`**; past it the space takes `/Alternate`, as a profile
   past that size always did.
4. **A type 4 program is decoded within `MAX_PROGRAM_BYTES` (1 MiB)** and refused past it, because a
   prefix of a program is a different program. 1 MiB is sixteen bytes for each of the 2^16
   instructions the compiler admits.

## Consequences

- A function, a profile or a program costs its reader what the reader can use, whatever the stream
  inflates to. A program over 1 MiB of text, which no producer writes, is refused by name.
