# 2363 — Linearisation and the incremental writer, audited against Annex F and §7.5.6

A read-only round on main at `e686f9c17`. It built nothing, and worked in the worktree
`pdf-viewer-audit3`. It audited `pdf-syntax`'s linearizer and incremental writer against
ISO 32000-2 Annex F, §7.5.4, §7.5.6, §7.5.8 and §14.4. It did this by reading the code and by
reading output files. The outputs came from the post-merge debug build: 40 corpus files and ten
synthetic ones. A hint-table reader written for the round, and calibrated by a planted defect,
checked them. The review is `doc/reviews/2363-linearisation-and-writer-audit.md`. Its findings are
in `doc/reviews/2363-linearisation-and-writer-audit/findings.json`: 6 findings, 1 high, 1 medium
and 4 low.

- **What holds**:
  - Every hint table in 99 linearised outputs states true numbers, positions, counts and lengths.
  - Annex F's structural sentences hold on all 99.
  - qpdf's count warnings are about which objects a page owns, not false values.
  - Updates keep the producer's bytes as a prefix and chain `/Prev` correctly.
- **The findings**:
  - W01: an update's stream number and `/Size` come from the trailer's `/Size`, so an
    understated one replaces an object in use. Reproduced: a page lost its font.
  - W02: a save with nothing to write appends an `xref` section with no subsection.
  - W03: a thread's beads are filed as shared objects, so a page's own bead is written in part 6.
  - W04: the outline group takes in a page that is outside the page tree, with its closure.
  - W05: the usage overstates `--object-streams disable`.
  - W06: cross-reference streams cap offsets at four bytes.
- **Not re-filed**: 2335-J08, 2326's reader findings, 2311-T06, 2308-T05, and ADR 1293's
  decided cases.
- **Owner question**: none.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk is
the machine's limit and the lane has no build directory. The round changed documentation only: one
review, its findings and this record. No gate ran (0 of 0).
