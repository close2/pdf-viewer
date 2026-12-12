# 2818 — The Windows face deletes a page and copies a document in

2026-12-12, `pdf-viewer-lane7`, branch `round-2818` (977595007). `doc/todo/35`'s first item, in part (ADR 6749).

- **Delete** (`pdf-projfs`): `PRE_DELETE` reaches `Projected::allow(Delete)`, which is `Vfs::remove`
  through the last listing's binding, so the tombstones and A1404's ordinals are the core's, per
  mount. A file a person made and never committed still goes without asking the document.
- **Copy under a new name**: `NEW_FILE_CREATED` probes `Vfs::create` and releases it, so a tombstone
  or a derived directory is refused at once in the core's words; `FILE_HANDLE_CLOSED_FILE_MODIFIED`
  (newly asked for in `windows-projection`, which hands `Provider::written` the file's path on
  disk) streams it through `create`, `write_at`, `flush` and `release`. A committed copy is
  discarded by the next `forget_all` (`Projection::discard`, dirty data allowed). The same two
  callbacks embed a file copied into `attachments/` and remove it on delete.
- **Refused by name**: rename, link, a first write into a projected file (A1532, `meta/info.json`).
- **Three faults the tests found**: the case-blind lookup listed `pages/`, which renumbers, so a
  tombstone answered as the next page — `Vfs::names` reads a directory without renumbering; the
  face's open files outlived a renumbering listing — forgotten at every whole listing; and Windows
  asks a one-name lookup as an enumeration (`ren` does; a plant refusing it failed the refusal test
  on the notebook) — `Provider::list` now takes `Listing`, and only `Whole` renumbers.
- **Tests**: `tests/writes.rs` (every platform): two deletions from one listing take pages two and
  five; a deleted name is not-found to entry, read, delete and copy; an append after a deletion
  leaves names five and six on their pages; a non-document copy and a `text/` create refused by
  name; an attachment in and out; a lookup between two deletions. `tests/projected.rs` (Windows):
  `del` of two names and `copy` to the append name from `cmd` over six pages that draw their
  numbers (`tests/support`; the annex's page files change bytes across an edit), read back through
  the folder's `text/`; the refusal test rewritten to rename, write and a non-document copy.
- **Notebook** (MSVC, own worktree at 4ab2f6803 + this diff): `pdf-projfs` 19 of 19, exit 0.
- **Teaching**: three walks' whole-walk stage names `doc/crate-map.md`; re-read, unchanged, stamped.

No owner audit file edited; `expected-failures-current.json` unchanged (empty). Ledger: no clause touched.

**Gates.** `final.sh` over `pdf-vfs pdf-vfs-ffi pdf-fuse pdf-projfs windows-projection`, `pdf-vfs`'s
worker added to bins, fuzz on: fmt, clippy, bins, windows 0; nextest 0 (187 passed, 2 skipped;
audit-diff failed 0, expected 0); doc, fuzz 0; conf 100 on this paragraph's placeholder and the
record's length alone. Record only; conformance alone rerun on it: exit 0.

**Left, in order.** (1) A1532's replacement here (a placeholder's first write). (2) `meta/info.json`'s
overwrite. (3) A name in another case past the pages a binding's document holds (ADR 6749).

Trap: a face's lookup that lists a directory is a listing — under `pages/` it renumbers the names.
