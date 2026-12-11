# 6653 — A converter refusal carries the error that caused it

Session 2806. Status: **accepted**. Context: review 2315 finding E15; CLAUDE.md principle 1 (every error
typed, propagated and handled somewhere deliberate); ADRs 6542 and 6565 (a source error carried whole).
Code: `crates/pdf-archive-convert/src/decision/cause.rs` (`Cause`), `decision.rs`
(`Because::NotBuiltYetFrom`, `Because::not_built_yet_from`, `Because::cause`, `refused_by_name_rows`),
`report.rs` (`describe`, the `cause` key), `drawn.rs` (`NotDrawn`); the sites in `fonts/pack.rs`,
`fonts/described.rs`, `fonts/described/from_pack.rs`, `fonts/described/undrawn.rs`, `fonts/rekeyed.rs`,
`fonts/machine_cid.rs` and `prepare/metadata.rs`.

## Context

The converter turned typed errors from `pdf-font`, `pdf-syntax`, `pdf-model`'s XMP writer and `png` into
constant sentences with `map_err(|_| ..)`. A refusal could say that a face would not take restated widths,
never which glyph or which em; that the written file did not reopen, never at which byte. `Because` was a
`Copy` enum of `&'static str` payloads, and `Decision::Refused(Because)` made `Decision` `Copy` as well.

## Decision

**The cause travels inside `Because`**, in one variant: `NotBuiltYetFrom(&'static str, Box<Cause>)`. Its
sentence is the constant `NotBuiltYet` would carry and its word is `not-built-yet`, because the kind of
*no* is the same; `Cause` is a typed enum of the sources, each held as its crate typed it. The report
prints the sentence as the line it always was and, under it, `stopped on <cause>`; the JSON gains a
`cause` key beside `because` and `reason`. Every site the review named, and the same pattern beside
them in those files, carries its error now. A refusal resting on another step's refusal carries that
refusal whole (`Cause::Step`). A PNG not drawn carries the decoder's error into the derivation's
sentence (`NotDrawn`). Three `|_|` stay: two `u16::try_from` counts, where the sentence is all there is
to say, and a `/ModDate` read by `Date::parse`, which returns an `Option`.

**Chosen by measurement**, both shapes measured as compiler errors on this tree:

- (a) cause inside `Because`: dropping `Copy` from `Because` and `Decision` gives **239 errors in the
  library** in one wave (98 `Copy` bounds, 50 moves out of a borrow, 73 uses after a move, and the
  rest). They were fixed with rustc's own suggestions — 131 clones and `.copied()` made `.cloned()` —
  and no signature changed.
- (b) `Because` kept `Copy`, the cause beside it: replacing the 497 `Result<_, Because>` with a
  non-`Copy` refusal pair gives **769 errors in its first wave** (662 type mismatches at the `Err`
  constructions), before its own moves and before the decision side, where a `Copy` `Decision` cannot
  hold the cause and every function turning an `Err` into a decision would also return a cause.

(a) is the smaller change and the clearer result: one value says why, whole. Never `String`.

**What `Copy` and `Eq` cost.** The decision table's refused-by-name rows were one const array
concatenated from the families, and the const concatenation needs `Copy`; they are now read through
the family slices (`refused_by_name_rows`). `RestateError` and skrifa's `ReadError` hold no `Eq`, and
skrifa's `DrawError`, `SerializeError` and `png::DecodingError` hold no equality at all (the last two
are not `Clone`): those three sit behind an `Arc` and compare by identity, so a refusal equals its own
clone and no two independent failures are called equal here. `Because`, `Decision`, `census::Standing`
and two report structs drop `Eq`; nothing compared them by more than `PartialEq`.

## Consequences

A refused conversion's report names the program that failed and how. Tests: `report::tests` (the two
lines, and the word unchanged), `fonts::pack::tests` (CFF), `fonts::machine_cid::tests` (a sixteen-unit
em names the glyph and the units), `prepare::metadata::tests` (the XMP writer), `drawn::tests` (PNG).
The reverse dependencies (`pdf-transform`, `quorra-transform`, `viewer-ffi`, `viewer-host`) and `fuzz`
compile unchanged. About a hundred `map_err(|_| ..)` sites in `pdf-transform`, `pdf-signature` and
`pdf-pki` remain the review's `remaining` and are not this decision's.
