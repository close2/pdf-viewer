# 2822 — The Windows face replaces a page and overwrites the information

2026-12-12, `pdf-viewer-lane7`, branch `round-2822` (6f63252db). `doc/todo/35`'s first item, in part (ADR 6781).

- **Replacement** (`pdf-projfs`): Windows asks a copy onto an existing name as a first write into a
  placeholder (`PRE_CONVERT_TO_FULL`, `Operation::Modify`). `Projected::replace` resolves the name,
  asks `Vfs::overwrite_meaning`, and for `ReplacePage` or `SetInformation` stages
  `Vfs::create_replacing` at once — the FUSE face's open (ADR 4232), so the name is bound to the
  page the last listing showed (A1404) and a tombstone's not-found reaches the writer before a byte
  is written. The close (`Provider::written`) streams the file into that staging and commits it;
  the committed file joins the copies `forget_all` discards.
- **`meta/info.json`**: the same two callbacks; `create_replacing` falls back to `create`, which is
  `SetInformation`.
- **Refused by name**: an embedded file's name (the core says the name exists; `Errno::Exists` is
  now "access denied", not an I/O error) and a derived file; rename and link as before.
- **Tests first** (`tests/writes.rs`): a replacement after a deletion from one listing keeps names
  four to six on their pages; a replacement of a deleted name is not-found with its sentence; an
  info overwrite reads back; a write into an embedded file is refused by name. `tests/provider.rs`'s
  refusal test now writes into `text/`; `tests/projected.rs` (Windows) runs `copy /B /Y` onto
  `pages\0002.pdf` and `meta\info.json` and reads both back through the folder, and its refusal
  test appends into `text\0003.txt` instead of a page.
- **Notebook** (MSVC, round 2818's worktree reset and given `4ab2f6803..` of `crates/`):
  `pdf-projfs` 24 of 24, exit 0, after two repairs outside the tree: the annex PDF copied over
  its checkout's, which does not open as a PDF, and `target/r2659/debug` granted `S-1-15-2-1`
  read and execute (ADR 5197) for the confined worker.
- **Teaching**: three walks' whole-walk stage names `doc/crate-map.md`, whose `pdf-projfs` row
  alone changed; none of the three names the crate; re-read for it, stamped.

No owner audit file edited; `expected-failures-current.json` unchanged (empty). Ledger: no clause touched.

**Gates.** `final.sh` over `pdf-vfs pdf-vfs-ffi pdf-fuse pdf-projfs windows-projection`, `pdf-vfs`'s
worker in bins, fuzz on: fmt, clippy, bins, windows 0; nextest 0 (191 passed, 2 skipped;
audit-diff failed 0, expected 0); doc, fuzz 0; conf 100 on this paragraph's placeholder alone.
Record only after it; conformance alone rerun on it: exit 0.

**Left, in order.** (1) A name in another case past the pages a binding's document holds (ADR
6749). (2) Q2160's feature question. (3) Whether a refused replacement's full file should be
discarded rather than shadow the page until `clear` (ADR 6781's cost).

Trap: resetting a reused notebook worktree drops its hand-made repairs (the annex's bytes, an ACL).
