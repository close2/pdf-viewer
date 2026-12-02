# 2471 — The document model, syntax and fonts audited since the last audits

2026-12-02, worktree `pdf-viewer-audit`, on main at `162df2279`. This was a read-only audit of what
changed in `pdf-model`, `pdf-syntax` and `pdf-font` since `a9e3fe024`, outside fixtures, tests and
XFA. It covered:

- the forms decided once from their bytes;
- the charstring defects drawn as `.notdef`;
- the symbolic TrueType readback (ADR 4263);
- the fresh copy, with the closure and unsigning walks;
- the memo budget and the read ahead;
- the form XObject clip, the author and `/NM` refusal, and the `GoToE` lookup;
- the moved DCT code's callers.

Review: `doc/reviews/2471-document-model-syntax-and-fonts-since-the-last-audits-audit.md`, with
findings `2471-M01` to `M07` (2 medium, 5 low).

- **M01.** The fresh copy's `/Encrypt` is made direct with no visited set. A shared graph under an
  unused key expands to 2^64 nodes, and past depth 64 a value becomes null with nothing said.
- **M02.** The copy keeps the source's revision 2 to 4 handler, where A1223 agreed revision 6. Asked
  as Q1635.
- **M03 to M07.** T04 refuses a glyph whose tail is a harmless `endchar`. Every embedded Type 1
  font decrypts its `eexec` section again on page one. A no-`.notdef` refusal says `.notdef` was
  drawn. `attachment::named` stops at 4096 entries and compares decoded text. The `/NM` check is
  quadratic.

ADR 4263's quotations and choice held. So did `markless.rs`'s admissions and its walk, the defect
walks' bounds, Algorithms 2 to 7 in `for_identifier`, and §12.7.4.2's widget reading. No `unsafe`
was added.

Nothing was fixed. One owner question was asked (Q1635).

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file, one question and this record. No gate ran (0 of 0).
