# 4136 — Every close commits, and the writer's last close files the whole file

Session 2425. Status: **accepted**. Context: review 2395 finding F19; RFC 0003 section 5.4;
libfuse's `fuse.h`, `struct fuse_operations::flush`; ADR 0864.

A FUSE `flush` arrives on every `close(2)` of every descriptor that shares the open file, and this
tree commits on `flush` because RFC 0003 section 5.4 makes it the commit point: its error reaches
the application's `close()` and `release`'s reaches nobody. A writer whose descriptor was
duplicated — a shell redirection, a `fork` after `open` — and whose duplicate closed first
committed the file as it stood, then failed `EEXIST` at its own close, and the document kept the
truncated file.

Two constructions were weighed. **Commit at the last close** is `release`, whose error no program
ever sees, and it would throw away the reason RFC 0003 put the commit on `flush`. **Commit only
on the handle that wrote** cannot be built: duplicates share one open file and so one handle, and
libfuse says of `flush`:

> It is not possible to determine if a flush is final, so each flush should be treated equally.
> Multiple write-flush sequences are relatively rare, so this shouldn't be a problem.

So every flush is treated equally and commits what the handle holds, and a later flush with bytes
written since **replaces what this handle filed**, as a regular file ends up holding every byte
written to it whatever closed when:

- an embedded file is filed again in one commit of two appended sections: the copy this handle
  filed is taken out of the tree (`Query::Detach` by its place), and the whole file is filed. The
  second section is computed by a worker of its own over the first's output, which no generation
  serves; the commit is still checked as one §7.5.6 append to the file on disk;
- the information dictionary is set again, which is what a second write of `info.json` means;
- pages are **not** inserted again: an insertion is a position and not a name, so there is nothing
  to replace, and a second insertion would put the pages in twice. That flush is refused by name,
  `VfsError::InsertedAlready` (`EEXIST`).

Cost: the truncated copy stays in the file's earlier revision, as §7.5.6 keeps every revision's
bytes; and a duplicated descriptor writing a page document can still insert a prefix that
recovery accepted as a document. Neither is new, and the second is now said rather than followed
by a silent second insertion.
