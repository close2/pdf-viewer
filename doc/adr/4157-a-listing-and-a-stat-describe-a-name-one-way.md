# 4157 — A listing and a `stat` describe a name one way

Session 2430. Status: **accepted**. Context: review 2395 finding F14; RFC 0003 section 5.5.

`listDir` reported every file 0444 and directory 0555; `stat` computed the bits from the core.
A file manager's view is built from the listing and its properties dialogue from a `stat`, so the
two disagreed, and neither carried a time or an owner.

Both now come from one function, `PdfWorker::entryFor`. The bits are `quorra_vfs_writable`'s: a
file is writable where writing or deleting it means something, and a directory where writing or
deleting a name *in* it does — the layout row's children — because that is what a file manager
reads a directory's write bit as when it offers paste and delete. Asking `write_meaning` of the
directory itself, as `stat` did, answered "read-only" for `pages/`. The answer is the layout
table's and generates nothing, so a listing asks it of every entry.

Every name is derived from the document, so each carries the document's own modification time,
owner and group. A commit rewrites the file and moves the time, which is how a file manager that
re-lists after ADR 4158's announcement learns that `0003.pdf` is a different page now. A listing
still states no size (decision 2 in `pdfworker.cpp`).
