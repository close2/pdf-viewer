# Round N — <subject> (read this whole, then `tools/round.sh <kind>`)

<one paragraph: where the subject comes from (an answer, a review, a carry), and what done is>

Worktree `~/fast/worktrees/pdf-viewer-<lane>`, branch `round-N`, build dir `~/fast/cargo-target/pdf-viewer-<lane>`;
export `BATCH_WORKTREE`, `BATCH_TARGET_DIR`, `BATCH_GATES_LOG=~/scratch/agent/batch-gates-<lane>.log` before `tools/`.
Beside it: <one line per other round: number, subject, lane, what to avoid>. The post-merge train's worktree is never touched.

## 0. The work
<numbered steps; only what is new to this round>

## 1. Read first
<the kind's list is printed by tools/round.sh; add only this round's ADRs, questions, files>.
Habits: `~/scratch/agent/round-habits-by-kind.md` § <kind(s)>.

## 2. This round
- Numbers: ADRs <a> to <b>; Q<q> if the owner's word is needed. Owns: <files>. Wall budget: <h> h.
- Gates: `~/scratch/agent/rN/final.sh` (written for you; the merge's recheck is this run). Its nextest failures must
  equal `expected-failures-current.json`'s for these crates, minus what you fixed: `audit-diff.py` prints the difference.
- The record: `doc/history/N-<slug>.md`, ≤ 40 lines.

## 3. The report
<the slot's own items>, then the fixed tail: ledger rows before/after; files touched; gates with exits and the
manifest difference; what is left, in order; trap or habit; the record's `wc -l`; duration `<n> s`; tool-use count.
Write `~/scratch/agent/msg-N.txt` in the shape of `msg-2000.txt`.
