# 6478 — A redaction or a merge that cannot place a copy refuses

Session 2784. Status: **accepted**. Context: CLAUDE.md principle 1 (no silent error swallowing) and
principle 3 (what a redaction writes is what it says it wrote); review 2315 findings E08 and E09.
Code: `crates/pdf-transform/src/redact.rs` (`carry`, `privatise`, `Privatising::carry` and the
functions above them), `merge.rs` (`duplicate_annotations`, `numbered`, `build_page`). Tests:
`redact::copy_refusal_tests`, `merge::numbering_tests`.

## Context

The redaction carries every value it keeps into the output's numbering through `carry` and, where a
value reaches a privately replaced object, through `privatise`. Both returned an `Object`: where the
assembly refused to copy, number or fill an object they answered `Object::Null` in its place, with
no comment and no report, so a redacted file could hold a null where a reference to retained
content stood while the person was told the redaction succeeded. The merge numbered a duplicated
page's annotations with `if let Ok(placed) = merge.assembly.reserve()`, leaving a refused one
unmapped and building the page on. Failing first: the tests naming the refusal did not compile
against routines that answered an `Object`, and a map with no way to say it was refused.

## Decision

**Refuse, never substitute.** `carry`, `privatise`, `Privatising::carry`, `restated_dict`,
`Carried::resources`, `mask_state`, `restated_holder` and `surviving_annotations` return
`Result<_, Refusal>`, and every caller already did, so the assembly's refusal reaches `redact` as
[`Refusal::Assembly`] with the assembly's own sentence. `duplicate_annotations` and the merge's
`build_page` do the same.

A null that is not a failure stays: past `MAX_DEPTH` a value is dropped by the rule the routine's
comment states, because the original it would name is the graph the copy replaces.

**The merge's numbering is passed in.** The assembly refuses `reserve` only past `u32::MAX` objects,
which no test can build, so `numbered` takes the reservation as a function and `duplicate_annotations`
passes the assembly's. The cost is one function where a loop stood; what it buys is a refusal a test
can reach, where the alternative was a `?` nothing checks stays.

## Consequences

- Review 2315 E08 and E09 are closed. The two `place` and one `reserve` failures inside
  `Privatising::carry` are refused the same way; nothing reaches them short of `u32::MAX` objects or
  a slot filled twice, which the routine's own bookkeeping excludes.
- The merge's `drop(merge.assembly.place(..))` for an annotation slot reserved a moment before stays
  as it is: its comment states why it cannot fail.
