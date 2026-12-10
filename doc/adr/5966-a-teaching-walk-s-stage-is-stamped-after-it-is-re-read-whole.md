# 5966 — A teaching walk's stage is stamped after it is re-read whole, and a change to its files fails until it is read again

Status: **accepted**, built. `doc/questions/A2193`; reviews 2321 (W57, fix groups G2–G8) and 2398;
ADRs 1023, 2003.

## Context

The six walks under `doc/teaching/` each end with a *Keeping this document true* section asking the
round that changes a file a stage depends on to re-read that stage. Nothing held it: review 2321
counted 118 commits on the page walk's files since the walk was last edited, and review 2398 found
the drift larger and a second hole, a re-read scoped to a diff that kept two false sentences. The
owner answered Q2193 (A2193): a per-walk content-hash stamp gate, each walk stamped only after its
G3–G8 re-read lands, and a change to a dependent file obliging a re-read of the whole stage that
names it.

## Decision

Check 8 of `tools/conformance/tests/teaching.rs`, in `teaching/stamps.rs`:

1. **A stage's dependencies are its Maintenance note's paths**, read with check 1's rule for a path
   (`words`, `claims_a_path`, `located`). The walks already declare them where a reader sees them;
   a second list would be one more thing to disagree. A `##` section with a note is a stage; *The
   whole walk* is one. Paths elsewhere in a stage's prose are not dependencies.
2. **The stamp is `doc/teaching/stamps.tsv`**: walk, stage, file, hash, one line each, sorted, so a
   diff names the stages a round says it re-read. The stage is named by its heading up to the dash,
   so retitling a subject does not orphan it.
3. **The hash is FNV-1a over 64 bits** of the file with each CR before an LF removed; a directory
   hashes its files' names and bytes in path order. The `conformance` crate takes no dependency a
   checker could stop running for (its manifest says why), and the question is neglect, not forgery.
4. **A stamped walk fails** for a file whose hash moved, a file a note names that no stamp holds,
   and a stamp for a file or stage the note no longer names; each fault names the stage and the
   command that stamps it (`TEACHING_STAMP='<walk>#<stage>'`, or the walk alone for every stage).
5. **A walk not yet re-read is in `UNSTAMPED`** with the fix group that owes it, and holds no
   stamp. Stamping it is refused while it is listed, and a stamp found for it fails; taking it out
   is the certification, done in the change that lands its re-read. **All six start unstamped**:
   none of G3-page, G4-pdfa, G5-text, G6-glyph, G7-form, G8-signature has landed.
6. **Calibrated in a tree of its own**: a change planted in one file fails naming that stage alone;
   a line-ending change does not; a file added to a note fails until stamped; stamping one stage
   leaves the other owed. A second test holds every walk's notes stampable now (one declaring stage
   per diagram, every file hashable), so the round landing a re-read is not first mending them.

## Consequences

- Until G3 lands the gate holds nothing on the real walks; that is A2193's order, not a gap.
- A round that edits `content.rs` after the page walk is stamped pays a re-read of the stages
  naming it, which is the cost review 2321 priced and the owner accepted.
