# 2449 — A copy onto a page replaces it, on both faces

Round 2449, in the worktree `pdf-viewer-lane4`, on main at `e23d254cb`. It built what the owner's
A1532 ("agreed", 2026-12-01) owes: an overwrite of an existing `pages/NNNN.pdf` replaces that page
with the copied document's pages, through both faces; a copy to a new position stays an insertion.
ADRs 4231 to 4233; ADR 4155 gains a pointer.

- **The verb** (ADR 4231): `pdf_transform::update::Edit::ReplacePage` splices the carried block
  into the victim's slot of its parent's `/Kids`, moves every ancestor's `/Count` by the pages
  carried less one, rebuilds §12.4.2's labels and frees the victim with the deletion's §7.5.6
  warning — one appended section. `pdf-vfs` carries it as `Write::ReplacePage` and
  `Query::ReplacePage` (wire kind 18), through the confined worker and the same `apply_update`,
  so the broker's prefix check and ADRs 4207 to 4209 hold unchanged. `Vfs::create_replacing`
  decides: a page name bound by the last listing (A1404) to a page that exists stages a
  replacement, a tombstone is `ENOENT`, everything else is `Vfs::create`. `Staged` now carries
  its meaning instead of its row; the names after a replaced page follow it until the next listing.
- **FUSE** (ADR 4232): an open for writing — `cp`'s `O_TRUNC`, which the kernel strips and sends
  as a `setattr` — calls `create_replacing`; `create` of a new name is unchanged.
- **KIO** (ADR 4233): `Mount::create` with `replace` onto a page stages the replacement; the
  embedded-file refusal stays. `QUORRA_VFS_MEANS_REPLACE_PAGE` (6) joins the header.
- RFC 0003 section 5.2 amended in place (a table row, the KIO paragraph, the binding paragraph);
  `doc/state-of-play.md` says six verbs. `Reason::NotOneOfTheFiveVerbs` is
  `NotOneOfTheWriteVerbs`, its sentence naming six.

**Failing tests first.** The transform and core tests (`tests/update.rs`'s two,
`crates/pdf-vfs/tests/a_page_replaced.rs`'s six) were written against a verb that did not exist.
With both face routes planted back to `create`, all four face tests failed: FUSE's new test
(`InsertPages` where `ReplacePage`), FUSE's existing `cp` test (19 pages, not 18), the C program
and the KIO client; restored, all four pass. KIO ran for real (KF6 present).

Left: a replacement is not in `write_corpus`'s corpus walk nor in the `vfs_write` fuzz target;
a tombstoned name past the current page count is still taken as an append by both faces.

**Gates.** Over `-p pdf-transform -p pdf-vfs -p pdf-vfs-ffi -p pdf-fuse`: fmt 0, clippy `-D warnings
--all-targets` 0, `cargo build -p pdf-sandbox -p pdf-media-worker -p pdf-transform -p quorra-sound
--bins` 0, nextest `--lib --bins --tests` under `xvfb-run -a` 0 (1754 passed, 32 skipped, nothing
against `expected-failures-current.json`), rustdoc `-D warnings --document-private-items` 0,
`cd fuzz && cargo check --bins` 0, `cargo test -p conformance` 0 once this record had this
paragraph. `viewer-ffi` and `viewer-host` depend on `pdf-transform`, match neither enum, and
`cargo check --tests` of both is 0; their nextest is the train's.
