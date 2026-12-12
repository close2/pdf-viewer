# 2826 — Two Windows mounts committing at once lose no edit

2026-12-12, `pdf-viewer-lane7`, branch `round-2826` (b027b2a3c). `doc/todo/35` item 3; ADR 6813.

- **Cause**: `FileBacking::commit_over` locks the document, asks `still_named` whether the path
  still names the locked file, then reads the key through the locked handle. Off Unix
  `still_named` answered `true`. A second mount that opened the document before the first
  commit's rename waits on the lock of the file the rename replaces (Windows renames over an open
  file: the standard library opens with `FILE_SHARE_DELETE`), and that file keeps its key — the
  generation the second update was computed from — so both commits answered `Ok` and the first
  embedded file was lost.
- **Fix** (`crates/pdf-vfs/src/generation.rs`): off Unix, `still_named` compares the length,
  modification time and creation time of the file the path names now with the held file's; a
  waiter after a commit is `Moved` (`ESTALE`). Not a second key: `LockFileEx`'s lock is the
  handle's, so a tail read through a fresh handle is a lock violation on the locked file. Unix
  keeps device and inode, unchanged.
- **Tests**: `a_file_renamed_over_the_held_one_is_no_longer_named` (unit, every platform).
  Notebook (MSVC, round 2818's worktree, `generation.rs` swapped in, workers rebuilt): it fails
  with the old `still_named` ("the replaced file still counts as the document") and passes with
  the new; `a_identity` 11 of 11 in each of 10 runs. CI's Windows job's confined-workers step
  gains `--test a_identity`.
- **Teaching**: no stamped file touched.

No owner audit file edited; `expected-failures-current.json` unchanged (empty). Ledger: no clause
touched (§7.5.6's row's reading is not changed: the update is still appended, only refused).

**Gates.** `final.sh` over `pdf-vfs pdf-vfs-ffi pdf-fuse pdf-projfs windows-projection
windows-sandbox`, `pdf-vfs`'s worker in bins, fuzz on: fmt, clippy, bins, windows 0; nextest 0
(198 passed, 2 skipped; audit-diff failed 0, expected 0); doc, fuzz 0; conf 100 on this
paragraph's placeholder alone, then rerun whole: exit 0. Notebook stage on the final source,
worker rebuilt first, `doc/`'s three symbolic links its checkout held as text replaced by their
files: `pdf-vfs` `--lib --tests` 111 passed, 2 ignored, exit 0 (13 failed before, every one on a
link's text, the same with main's `generation.rs`).

**Left, in order.** (1) A file identity (volume and file index) in place of the attributes once
the standard library states it (ADR 6813's cost). (2) A refused replacement's file shadowing the
page until `clear` (ADR 6781's cost). (3) `--install` on a Windows with `Client-ProjFS` off and
from a non-elevated token, seen by a person.

Habit: a stub that answers "yes" on the other platform is a claim to test there, not a default.
