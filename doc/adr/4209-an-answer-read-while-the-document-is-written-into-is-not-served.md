# 4209 — An answer read while the document is written into is not served

Session 2443. Status: **accepted**. Context: review 2395 finding F17 (the in-place half ADR 4137
left); RFC 0003 section 5.4's "\[n]o reader ever receives a splice of two generations".

**The finding, as ADR 4137 left it.** A generation's key and bytes come from one open, so a
*rename* landing after the open leaves the generation a true answer about the file it holds. A
program that writes *into* the same file is different: the worker reads the document lazily
through the descriptor, so an answer read across such a write may be built from the old
cross-reference table and the new bytes, labelled with the old key, cached under it and handed to
a reader. A test (`tests/a_replace.rs`) rewrites a document in place, between the inventory and
the read of an embedded file, with one of the same layout: the mount served the new document's
bytes under the old document's key.

**The decision.** `Backing::snapshot` returns a `Snapshot`: the key, the bytes, and a `Witness`.
`FileBacking`'s witness is a duplicate of the very descriptor the bytes are read from (`Open`), and
asking it is that descriptor's key — `fstat` and a positional read of the tail, which moves no
cursor the bytes share. `MemoryBacking`'s bytes are a copy nothing can write into (`Unwatched`), as
are the trait default's. Every question a generation's worker is asked goes through
`Current::ask`, which asks the witness after the answer, and an answer read while the key moved is
not served: `VfsError::Rewritten`, `ESTALE`, which Linux's path walk answers by looking the name up
once more. Nothing of it is cached. The next operation reads the path's key, which the write moved
as well, and builds a generation of what the file holds then. The page count read while a
generation is built is checked the same way.

**What is served, stated.** An answer whose descriptor key was the generation's after it was read:
the old document's, whole. A virtual file already open keeps the bytes it was opened with. What
the witness cannot see is what the key cannot see: a write in place that keeps the length and the
last `startxref` and lands within one tick of the file system's clock — on Linux 6.12, a scheduler
tick on a file system without fine-grained timestamps. On platforms without a positional read the
witness compares the length and the time only, because reading the tail would move the cursor the
bytes are read through.

**What it costs.** One `fstat` and one read of the last 4 KiB per question to the worker, against a
question that crosses a process boundary and parses the document.

**Rejected.** A private copy of every generation's bytes: the document's size in memory per mount,
for a case the key already catches at the next operation. Retrying inside the mount: a program
writing in a loop would hold the operation for as long as it wrote, and `ESTALE` hands the retry
to the caller that can decide.
