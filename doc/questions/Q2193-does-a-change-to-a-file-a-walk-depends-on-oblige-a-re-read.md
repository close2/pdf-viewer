# Q2193 — Does a change to a file a walk depends on oblige a re-read of the walk?

Asked by round 2692, 2026-12-10, for review 2321's W57. **Not blocking**: review 2321's G3–G8
re-reads go ahead whatever the answer, and so do the gates already built for W58 and W59.

## The situation

The six walks under `doc/teaching/` each name the files they describe, and each has a *Keeping this
document true* section asking whoever changes one of those files to re-read the stage that
describes it. Nothing reads that section. `tools/conformance/tests/teaching.rs` holds names,
`Type::member` pairs (W59), clause numbers and quotations (W58), but no sentence. Review 2321
counted the drift: the page walk's 45 files had taken 118 commits since the walk was last edited,
and every high finding of that review was in that drift. Review 2398 counted again three weeks
later and found it larger (page 154, PDF/A 124, text 111). It also found a second hole: a rewrite
"to follow the code" re-read only the sentences its own change touched, and kept two that earlier
ADRs had already made false.

Review 2321 proposed the check: a stamp for each walk holding the content hash of each file it
depends on at its last re-read, failing when a file changes and the walk has not been re-read and
re-stamped. Round 2688 argued that the premise holds, but that a stamp taken *before* G3–G8's
re-reads would certify the drift those reviews measured as read. The stamp can only follow the
re-reads. Whether to build it at all is a duty laid on every future round that edits a crate, and
that duty is yours to set.

## The questions

1. **The duty.** When a round changes a file a walk depends on, must it re-read that walk in the
   same round? (a) Yes, held by a per-walk stamp gate, each walk stamped only when its G3–G8
   re-read lands, so no walk is certified before it is read. (b) Yes as a written rule, the
   *Keeping this document true* sections as now, with no gate. (c) No: the walks are re-read only
   in periodic audits like 2321 and 2398. **Recommended: (a).** Reviews 2321 and 2398 measured
   (b), and the drift grew between them.
2. **What a re-read is.** If (a): is the obligation the stage that names the changed file, or the
   whole walk? **Recommended: the whole stage**, not the sentences the diff touches. Review 2398's
   second hole is a diff-scoped re-read that kept two false sentences. A stage is short enough
   that a round touching `content.rs` pays minutes, not a round.

## What happens meanwhile

G3–G8 proceed in their drift order. No stamp is written until this is answered, and none for a walk
before that walk's re-read.
