# 2470 — The viewer core, the host layer and the C ABI audited since the last audits

2026-12-02, worktree `pdf-viewer-audit`, on main at `e6899f6d3`. This was a read-only audit of what
changed in `viewer-core`, `viewer-host` and `viewer-ffi` since `a9e3fe024`: the fresh copy, the one
writer, the revocation fetch and store save, the read ahead and the kept pages, the memo budget and
the annotation author, the asked extraction and press, dropped files, and the new `quorra.h` entries.
Review: `doc/reviews/2470-viewer-core-host-and-abi-since-the-last-audits-audit.md`, with findings
`2470-V01` to `V15` (5 medium, 10 low).

- **V01.** The unsaved mark comes off when the bytes are handed to the host, not when they are
  written. A failed write leaves no mark and no way back.
- **V02.** A save is reported without `sync_all`, so a writeback or close error is lost.
- **V03.** The confined save checks against the path's file now, not the file the worker read. An
  atomic replace refuses every save.
- **V04.** One question slot, overwritten by every ask: a held save can be dropped and the "yes"
  given to another operation.
- **V05.** "Save a copy" goes to the focused document, not the one the offer named.
- **V06 to V15.** A declined store save still marks the store. The session ABI cannot reach
  SAVE_REVOCATION. Four header statements are wrong. A URL is taken lossily. The author keeps line
  feeds. The budget holds two stores separately. Two silent "yes" answers. A read-ahead panic is
  only traced and aborts in release. A doc comment is misplaced. Non-UTF-8 dropped names are refused.

2468-S03 and 2466-B01 were candidates and are left to those reviews.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
