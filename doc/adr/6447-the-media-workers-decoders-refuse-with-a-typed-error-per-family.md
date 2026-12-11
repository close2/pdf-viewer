# 6447 — The media worker's decoders refuse with a typed error per family

Session 2780. Status: **accepted**. Context: CLAUDE.md principles 1 and 3; review 2315 finding E12;
ADR 3381 (the media wire). Code: `crates/pdf-media-worker/src/wire.rs` (`WireError`),
`mp4.rs` (`Mp4Error`), `aac.rs` (`AacError`), and their callers in `worker.rs`, `client.rs` and
`client/video.rs`. Tests: `crates/pdf-media-worker/tests/typed_errors.rs`.

## Context

Every `decode_*` of the media wire, `aac::Session::new` and `decode`, and `mp4.rs`'s readers
returned `Result<_, String>`. These read bytes a confined worker or a hostile file wrote, and a
caller could tell a frame cut short from a length past a bound or an unknown flag only by reading
the English. Failing first: the test file naming the variants did not compile, three unresolved
imports.

## Decision

One `thiserror` enum per decoder family, and **every message kept byte for byte**: the `Display` of
each value is the sentence the refusal said before, so nothing a person reads or a test matches
changed, and no input is accepted or refused differently.

- **`WireError`**: `Version`, `Empty`, `Truncated`, `WrongLength`, `PastABound`, `UnknownValue`,
  `Inconsistent`. A variant names the kind a caller can act on and carries the sentence; a
  truncation's sentence is always a literal, so `Truncated` holds a `&'static str`.
- **`Mp4Error`**: `Truncated { what }` and `Missing { child, parent }`, which the two helpers that
  built most of its sentences now construct, and `Misplaced`, `PastABound`, `Unsupported` and
  `Inconsistent` for the rest.
- **`AacError`**: structured throughout — the object type, the channels and rate, the two formats,
  the counts — because each of its eight sentences is one shape.

Fields where a sentence varies stay a sentence: no caller reads a bound or an offset back out of a
refusal, and a field nothing reads would be a second copy of the sentence to keep in step.

**The worker's refusal stays a sentence.** `Worker::answer` sends what it refuses as the text of a
refused frame across the process boundary, so it converts each typed error there, explicitly, with
`to_string`; the host's `MediaError::Refused` keeps its public shape the same way.

## Consequences

- `sound.rs` and `wave.rs` still refuse with a `String`, and `confined-transport`'s frame decoders
  with `Malformed(String)`: review 2315 E12's other half, for the round that takes those families.
- A refusal moved to another kind, or reworded, fails `typed_errors` by name.
