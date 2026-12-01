# 4137 — A generation is read from one open, and a write that landed is reported as landed

Session 2425. Status: **accepted**. Context: review 2395 findings F13 and F17; RFC 0003
section 5.4; ADR 4053.

**F17.** A generation was built from two looks at the file: the key from one open and the bytes
from another, so a replacement landing between them labelled the new bytes with the old key —
the broker spliced two generations before any reader asked. `Backing::snapshot` answers both from
one look. `FileBacking` opens the file once, takes the key from that descriptor (`fstat` and a
read of the tail), and hands the same descriptor on as the bytes at the length the key states;
`MemoryBacking` reads both under its lock. The trait's default, for a backing that can do
neither, reads the key on both sides of the bytes and reads again where it moved, at most
`SNAPSHOT_ATTEMPTS` times, after which it says the document would not hold still.

Left: the worker reads lazily through the descriptor it was handed, so a program that rewrites the
file *in place* rather than replacing it changes the bytes under a generation still being served.
Holding a private copy of every generation would cost the document's size in memory per mount;
it is not built, and the next operation's key still finds the change.

**F13.** A commit replaced the file and then built the next generation, and a failure there — a
worker that would not start, a count that could not be read — returned an error from `flush`,
telling `close(2)` that a write which landed did not, and the next close applied it again.
`Committed::unserved` now carries why the generation after the write was not read, the same
sentence is among its warnings, and the write is marked committed. `to` is the key read after
the write where it could be read and `from`'s where it could not; `pages` is the count before the
write, because nothing has counted the new file. The mount's `ours` stays set, so the next
operation that does read it serves it as this tree's own edit. Where the unread commit inserted
pages, the names under `pages/` become positions at once rather than follow a guessed count.
