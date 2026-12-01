# 4233 — KIO's overwrite of a page replaces it

Session 2449. Status: **accepted**; supersedes ADR 4155's refusal of an overwrite onto a page.
Context: A1532; review 2395 finding F15; ADRs 4155, 4231.

ADR 4155 stands in its first half: `quorra_vfs_create` without `replace` answers an existing name
with `EEXIST`, which the KIO face maps to `ERR_FILE_ALREADY_EXIST` and a file manager turns into
its "replace?" question. Its second half refused the overwrite onto `pages/NNNN.pdf` by name,
because the tree had no verb that replaces a page. ADR 4231 is that verb, so `Mount::create` with
`replace` onto an existing page now stages it through `Vfs::create_replacing`: the person who
answered "replace" gets the page replaced by the copied pages, in one update. Onto
`attachments/NAME` the refusal by name stays — replacing an embedded file is still not one of
section 5.2's verbs — and `meta/info.json` is replaced as before.

`quorra_vfs.h` gains `QUORRA_VFS_MEANS_REPLACE_PAGE` (6) so that every `Write` has a number; no
row states it, so `quorra_vfs_write_meaning` does not answer it. `kio/test/drive_the_worker.cpp`
holds the route: the overwrite of `0002.pdf` succeeds and the count stays at four, where an
insertion would have made five.
