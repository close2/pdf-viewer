# 2403 — The folder view deletes the page you saw and reads the file you named

Round 2403, in the worktree `pdf-viewer-lane3`, on main at `ee0bede1e`. It fixed review 2395's
F01 to F05 and F10, and part of F06, F07 and F11, under the owner's answer A1404. Each fix has a test
in `crates/pdf-vfs/tests/a_identity.rs` that failed on the sources at HEAD (seven at once, with the
fix reverted and the test kept; F10's alone, likewise) and passes with it. ADRs 4051 to 4053.

- **F01, F05, F11** (ADR 4051): an embedded file is asked for by its place in the worker's
  inventory (`Query::ExtractAttachment { ordinal }`, `Query::Detach { ordinal }`, the transform's
  new `Action::SaveAt` and `RemoveAt`). A removal takes the tree entry whose key is the file's name
  and whose specification reaches the same stream; a file only an annotation or `/AF` carries is
  refused by name (`Refusal::NotInTheTree`). Tree keys are compared as text. A path component may
  be printable UTF-8; `safe_name` replaces a bidirectional control with `_`; the unique names are
  a set with a next suffix per name.
- **F03, F04** (ADR 4052): `page_names::PageNames` binds each `pages/` name to its page until the
  next listing, per mount, with tombstones; insertion stays positional; a foreign edit ends the
  binding. `path::ordinal` reads any zero-padded spelling at least four digits wide, and the
  document's width decides.
- **F02, F06, F07** (ADR 4053): `Backing::commit_over` re-reads the key under `FileBacking`'s
  exclusive `flock`, checks the locked inode is still the path's, checks the prefix, then renames.
  The temporary file is `create_new` with the document's mode, and the path is resolved through a
  symbolic link first.
- **F10**: a write in flight shows only where the document has no file of that name.
- RFC 0003 sections 4 and 5.2 now say what A1404 decided.

Left, in the review's order: F06's crash leftover, F07's group, ACLs and extended attributes,
F08, F09 and F15 (the KIO face's C++, not in this round's crates), F12 (suffixes follow inventory
order), F13, F14, F16 to F19.

**Gates.** Over `-p pdf-vfs -p pdf-vfs-ffi -p pdf-transform -p pdf-fuse`: fmt, clippy
`-D warnings --all-targets`, `cargo build -p pdf-sandbox --bins`, and nextest `--lib --bins
--tests` under `xvfb-run -a` (1684 passed, 32 skipped, none failed, nothing against
`expected-failures-current.json`); rustdoc `-D warnings --document-private-items` for `pdf-vfs`
and `pdf-transform`; `cd fuzz && cargo check --bins`; `cargo test -p conformance`.
