# 2345 — The Type 1 and CFF interpreters and font writing audited

A read-only round on main at `1acbe1ef0`. It built nothing, and worked in the worktree
`pdf-viewer-audit5`. It audited `pdf-font`'s charstring paths, the `read-fonts` 0.44.0 interpreter
they hand every charstring to, and the subset and font writers. They were read against the Adobe
Type 1 Font Format, Technical Notes #5176 and #5177, and ISO 32000-2 §9.9 and §9.9.2. The review is
`doc/reviews/2345-type1-cff-and-font-writing-audit.md`, with 11 findings in its `findings.json`:
3 medium and 8 low.

- **What holds**:
  - decryption, the number encodings and most operators;
  - the INDEX, DICT, FDSelect, charset and encoding formats;
  - ADR 2180's FDArray matrix composition;
  - every subset closure (TrueType composites, CFF subroutines, seac composed);
  - §9.9.2 tags and their collision guard, and ADR 2572's budget.
- **Medium**:
  - T01: a flex in a seac accent loses the accent's offset, and Type 1 programs restated as CFF
    carry it.
  - T02: Type 2's arithmetic, storage and conditional operators are not implemented.
  - T03: a Type 1 quarter-turn `/FontMatrix` refuses the whole program.
- **Low**:
  - T04: `endchar` in a subroutine does not end the glyph.
  - T05: two inherited Type 1 readings are unrecorded.
  - T06 and T07: Type 1 units per em is rounded, and fractional width defaults are floored.
  - T08 to T10: the OtherSubrs `pop` protocol, silent operand repair, and an unread
    `CharstringType`.
  - T11: the three font documents are not under `doc/`.
- **Owner question**: Q1264, whether the tree may carry patched `read-fonts`.

The Type 1 side and the CFF/Type 2 side of the dependency each went to a Sonnet subagent. Every site
filed was re-read here. The review says why each of the four items not filed was left out.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory. The round changed documentation only: one
review, its findings, one question and this record. No gate ran (0 of 0).
