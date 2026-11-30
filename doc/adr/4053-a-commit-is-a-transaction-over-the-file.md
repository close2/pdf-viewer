# 4053 — A commit is a transaction over the file

Session 2403. Status: **accepted**. Context: review 2395 findings F02, F06 and F07; RFC 0003
section 5.4; ADR 4039.

A commit read the generation key when it began, asked the worker for the update, checked §7.5.6's
prefix against the file as it was at that later moment, and renamed a temporary copy over the
document, with nothing held between the check and the rename. Two mounts of one file — two KIO
workers side by side — both checked against the original and both renamed, and one edit was lost
while both reported success; a foreign revert to an earlier revision is a prefix of the update and
was silently undone.

`Backing::commit_over(from, bytes, check)` is the transaction: the key read again must be `from`,
the generation the update was computed from, and `check` (the prefix) runs against the bytes as
they are at that moment, and only then is the file replaced. `FileBacking` holds an exclusive
`flock(2)` on the document from the second reading to the rename. The lock is on the file the path
named when it was opened and the first commit's rename gives the path a new file, so a mount that
waited compares the file it locked with the one the path names now (device and inode) and is
`ESTALE` if they differ. `MemoryBacking` does the three steps under its own mutex; the trait's
default does them in order, which is a transaction within one mount only and is documented as such.

The temporary file is opened `create_new` with the document's mode, so a planted link is refused
and the bytes are never readable more widely than the document; and the path is resolved through
a symbolic link first, so the link stays a link and its target gets the update.

Cost: the lock is advisory. A program that takes none is not held off, and what refuses it is the
key read again under the lock — its own write changes the length or the time.
