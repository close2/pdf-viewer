# 2365 — The navigational documents, audited

A read-only round on main at `e686f9c17` that built nothing, worked in the worktree
`pdf-viewer-audit5`. It audited the documents a new reader is sent to first against the workspace,
the code and the machine. The review is `doc/reviews/2365-navigational-documents-audit.md`, and its
findings are in `doc/reviews/2365-navigational-documents-audit/findings.json`: 10 findings, 2 high,
2 medium and 6 low.

- **B01.** state-of-play names the owner's 2026-10-14 code-improvement word as the current target;
  A681 replaced it on 2026-10-27.
- **B02, B10.** CLAUDE.md's memory sentence (MemoryHigh, no swap) and its lock sentence (a bare
  flock) no longer describe the machine; Q1296 asks the owner for the edit.
- **B03.** PLAN.md §7 sends a reader to environment.md's notebook-era machine section.
- **B04 to B06.** Two crates with no crate-map row, a false "only module that parses XML", and three
  dependency sentences that differ from the manifests.
- **B07 to B09.** One dead held-document path, counts in prose, five before/after sentences.

Thirty state-of-play claims from 21 sections were checked against the code and all hold; every ADR
and Q/A reference in the twelve files read resolves. Reviews 2307 to 2346 were checked for overlap.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
