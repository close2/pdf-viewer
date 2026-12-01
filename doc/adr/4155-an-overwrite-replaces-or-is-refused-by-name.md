# 4155 — An overwrite replaces, or is refused by name

Session 2430. Status: **accepted**; its refusal of an overwrite onto a page is superseded by ADR 4233. Context: review 2395 finding F15; RFC 0003 sections 5.2 and 5.3.

KIO's `put` carries an `Overwrite` flag, and its contract is that without it an existing name is
`ERR_FILE_ALREADY_EXIST`; a file manager turns that into its "replace?" question and repeats the
`put` with the flag when the person says yes. The KIO face ignored the flag, so a copy onto an
existing `pages/0002.pdf` inserted a page before it — with or without the person's "replace".

`quorra_vfs_create` now takes `replace` (0 or 1, anything else `NUMBER_OUT_OF_RANGE`), and
`pdf-vfs-ffi`'s `Mount::create` asks first whether the tree holds the name:

- without `replace`, an existing name is `EEXIST`, which the face maps to KIO's own code;
- with it, the name is replaced where a write there *is* a replacement (`meta/info.json`'s
  §14.3.3 entries); onto `pages/NNNN.pdf` (an insertion) and `attachments/NAME` (already filed)
  the overwrite is refused with `EPERM` and a sentence, because a person who answered "replace"
  consented to a replacement and not to an insertion. A row the layout refuses is refused by the
  core as before.

Existence is asked of a `stat`, not of the parent's listing: a listing of `pages/` is when its
names are renumbered (A1404), and a write must not move the names a person is still using. A
`stat` of an absent name fails before anything is generated.

What it costs: through KIO a page can now be inserted only at one past the end, because every
other position is an existing name. Replacing a page in place is a new core verb (an insertion and
a deletion in one §7.5.6 update, through the confined worker), which this round does not own;
`doc/questions/Q1532` asks whether to build it. The FUSE face's `O_TRUNC` onto an existing page
has the same question and is not changed here.
