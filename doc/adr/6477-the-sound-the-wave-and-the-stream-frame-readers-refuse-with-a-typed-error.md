# 6477 — The sound, the WAVE and the stream frame readers refuse with a typed error

Session 2784. Status: **accepted**. Context: CLAUDE.md principles 1 and 3; review 2315 finding E12;
ADR 6447 (the media wire's half, whose shape this follows); ADR 3501 (the streaming arm). Code:
`crates/pdf-media-worker/src/sound.rs` (`SoundError`), `wave.rs` (`WaveError`), `client.rs`
(`MediaError::Format`); `crates/confined-transport/src/stream.rs` (`Malformed`,
`StreamError::Violation`) and `ring.rs`. Tests: `crates/pdf-media-worker/tests/typed_errors.rs`,
`crates/confined-transport/tests/typed_errors.rs`.

## Context

After ADR 6447, three families still refused with a bare sentence: `SoundFormat::refusal` and
`sound::decode` (`Option<String>`, `Result<_, String>`), `wave::layout` and its two helpers
(`Result<_, String>`), and `confined-transport`'s frame readers, whose `Malformed` was a newtype over
a `String` that the stream then copied, as a string, into `StreamError::Violation`. At the boundary
where a worker's bytes are read, a caller could tell a frame cut short from a length past a bound or
from an item out of turn only by reading the English. Failing first: both test files naming the
variants did not compile.

## Decision

The same shape as ADR 6447: one `thiserror` enum per family, **every message kept byte for byte**,
so no input is accepted or refused differently and nothing a person reads changed.

- **`SoundError`** is structured throughout, as `AacError` is, because each of its seven sentences
  is one shape: `NoRate`, `NoChannels`, `Bits`, `CompandedBits`, `LittleEndianBits`, `FloatBits`
  and `PastTheLimit { samples, limit }`.
- **`WaveError`**: `NotWave` and `DataBeforeFormat` (each one sentence), `Truncated`, `PastABound`,
  `Unsupported` and `Inconsistent` carrying their sentence, and `Sound` carrying the sound decoder's
  refusal whole, `#[error(transparent)]`, where the format a file states is one it refuses.
- **`Malformed`** becomes an enum of the kinds a stream frame can be wrong in: `Truncated`,
  `WrongLength`, `OutOfRange` (a grant of nothing as well as a size past a bound), `UnknownValue`,
  `OutOfTurn` (after the end, out of sequence, past the credit, a kind a stream does not carry, a
  stop the host had not sent) and `Inconsistent` (an item the worker's ring does not hold).
- **`StreamError::Violation` carries the `Malformed`**, so the host keeps the kind past the
  stream; its `Display` prints its own words and then the same sentence it printed before.

Three conversions stay sentences, each where the type has nowhere further to go: the worker's
`answer` sends a refusal across the process boundary as text (ADR 6447); `read_control` wraps the
grant's refusal in the `io::Error` it returns, which keeps it as the error's source;
`RingError::Shape` is the host's own request for a ring, not a worker's bytes, so its kind is
`Shape` whatever the reader's was, and it carries the reader's sentence. **`MediaError::Format`
carries the `SoundError`**: it is the host's own reading of Table 305's entries, before anything
crosses to the worker, so nothing stands between the reading and its caller.

## Consequences

- Review 2315 E12 is closed: no public reader of `pdf-media-worker` or `confined-transport` returns
  a `String` error.
- A refusal moved to another kind, or reworded, fails `typed_errors` in either crate by name.
