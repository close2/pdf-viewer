# 2784 — The sound, WAVE and stream readers typed, and three refusals no longer swallowed

2026-12-11, `pdf-viewer-lane6`, branch `round-2784` (7ca0afd10). The audit lane: review 2315's E12
rest, E08, E09 and E10, each re-verified first (`sound.rs`, `wave.rs` and `Malformed` on `String`;
`carry`'s and `privatise`'s `Object::Null`; `merge.rs:1872`'s and `certification_path.rs:923`'s `if let Ok`).

- **2315-E12, the rest** (ADR 6477): `SoundError` (seven structured variants; `SoundFormat::refusal`
  and `sound::decode`), `WaveError` (`NotWave`, `DataBeforeFormat`, four sentence kinds, and `Sound`
  carrying the decoder's refusal whole), and `confined-transport`'s `Malformed` an enum of six kinds
  (`OutOfTurn` for what the stream's contract forbids where it came). `StreamError::Violation` and
  `MediaError::Format` carry the typed value; every message byte for byte. Failing first: both
  `tests/typed_errors.rs` did not compile (three new tests, eight in the transport's new file).
- **2315-E08, E09** (ADR 6478): `carry`, `privatise` and the six functions between them and their
  fallible callers return `Result<_, Refusal>`; the assembly's refusal is `Refusal::Assembly` with
  its own sentence. The merge numbers a duplicated page's annotations through `numbered`, its
  reservation passed in because `reserve` refuses only past `u32::MAX` objects. Failing first: the
  tests (`redact::copy_refusal_tests`, an assembly of no source; `merge::numbering_tests`) did not
  compile against routines answering an `Object` and a bare map.
- **2315-E10** (ADR 6479), **premise refuted**: `search` counts an unreadable trust point unexamined
  before `attempt`, so `owned_path`'s re-parse could not fail; it now appends the parsed anchor. The
  new test passes with this change reversed (run so), and pins the finding's question.
- `tools/stream-witness`'s test read `Violation`'s old `String`; it asserts `Malformed::UnknownValue`.
  Teaching: `how-text-is-selected-and-copied.md` Stage 1 and `how-a-signature-is-verified.md` Stage 4
  re-read whole against `redact.rs` and `certification_path.rs`; nothing false (Stage 4's item 5
  says an anchor not examined leaves a condition not evaluated); stamped.

No owner audit file edited. No ledger row moved (no ISO 32000 clause's reading changed);
`expected-failures-current.json` unchanged, its list already empty.

**Gates.** `final.sh` (`-p confined-transport -p pdf-media-worker -p pdf-transform -p pdf-signature
-p stream-witness`, clippy with `conformance`, `fuzz`, and `dependents`: `cargo check --tests` of
`viewer-host`, `viewer-confined`, `pdf-vfs`, `quorra-transform`, `pdf-font`), one run on the final
source, its stamps equal: fmt, clippy, bins, windows, nextest (1383 passed, 18 skipped; failed 0,
expected 0), doc, fuzz and dependents 0; conf 100 on this record's Gates line alone, 0 once written (540 passed).
A first run: clippy 101 (`needless_pass_by_value`, the helper since inlined), windows 101 (the
witness's test above).

**Left, in order.** (1) ADR 6445's two extent departures, with the converter's fixtures. (2) `HELD`'s
files: `pdf-colour`'s (`function.rs` 100, `icc.rs` 61 first), `cff.rs`, `variable_text.rs`.
(3) 2315-E11 (`pdf-vfs`'s `generation().ok()` after a commit), then Q067's E13 to E17.
