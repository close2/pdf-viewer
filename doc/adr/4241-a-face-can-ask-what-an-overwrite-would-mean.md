# 4241 — A face can ask what an overwrite would mean

Session 2451. Status: **accepted**. Context: ADR 4231 (which rejected a layout column
`on_overwrite`), ADR 4233, ADR 4155; RFC 0003 section 5.2 as A1532 amended it.

`quorra_vfs_write_meaning` answers the layout row's two meanings, and no row states
`QUORRA_VFS_MEANS_REPLACE_PAGE`: whether a page name holds a page to replace is a fact about the
document and the last listing, not about the row. So a file manager could not word its "replace?"
question as what would happen.

**The decision.** A second question, beside the first and leaving it unchanged:
`quorra_vfs_overwrite_meaning(mount, path, &out, &why)` answers what `quorra_vfs_create` with
`replace` set would stage, staging nothing. It is `Mount::overwrite_meaning`, which asks the same
questions in the same order as `Mount::create` — the embedded-file refusal by name (ADR 4155), then
the core — and `Vfs::overwrite_meaning`, which shares `Vfs::create_replacing`'s decision
(`Vfs::replacement`) and otherwise `Vfs::create`'s location (ADR 4240). So what a face offers and
what the write does are one decision, not two kept alike. It reads the document, as a create does;
`quorra_vfs_write_meaning` still reads only the table. A refusal is `QUORRA_VFS_REFUSED` with the
refusal the create would give; `EEXIST` cannot arise, because the question is asked as a replacement.

The header declares it, `tests/header_and_library_agree.rs` and `tests/unsafe_position.rs` count
47 entry points, and the C program asks it of a page (6), of the name after the last page (1) and of
`meta/info.json` (5). `QUORRA_VFS_ABI_VERSION` is unchanged: a function is added and no struct
passed by value changes.

**Rejected.** A third out-parameter on `quorra_vfs_write_meaning`: it would change an existing
signature for a document-dependent answer in a call that is promised to generate nothing.
