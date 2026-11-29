# 2395 — The virtual file system audited

A read-only round on main at `8f01d8ddd`. I worked in the worktree `pdf-viewer-audit3`. It built
nothing and fixed nothing. It read `pdf-vfs` (layout, paths, inventory, reading, writing, commit,
the generation key, the cache's interface, consent), the parts of `pdf-vfs-ffi` a face uses to
find and open a document, the KIO worker's verbs, and the attachment lookups in `pdf-transform`
and `pdf-model` that the tree's names resolve through. The review is
`doc/reviews/2395-vfs-audit.md`, and its findings are in `doc/reviews/2395-vfs-audit/findings.json`:
19 findings, 3 high, 8 medium and 8 low.

- **F01.** A suffixed attachment name reads another file's bytes, and deleting it removes another
  entry.
- **F02, F06, F07, F13, F19.** The commit: a lost update across mounts, the temporary file, a
  symbolic link replaced, a written commit reported as failed, and a partial commit.
- **F03, F04.** Page names: a multi-select delete removes the wrong pages, and a document of 10 000
  pages or more lists names that do not resolve.
- **F05, F11, F12.** Attachment names: Unicode names are listed and unreadable, uniqueness costs
  n³, and suffixes move after an edit.
- **F08, F09, F14, F15.** The KIO face: no change notification, an unbounded upload buffer,
  disagreeing permissions, and the Overwrite flag ignored.
- **F10, F16, F17, F18.** A staged write shadows a page, a worker's count sizes an allocation, the
  key and the bytes come from two opens, and the staging ceiling is per write.

Held: no name escapes its directory, `check_appended` is on the only writing path, an abandoned
write changes nothing, and the cache is emptied on a new key. One owner question was written:
`doc/questions/Q1404` (positional deletion, and UTF-8 names).

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
