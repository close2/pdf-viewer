# 4239 — A replacement is walked over the corpus and fuzzed

Session 2451. Status: **accepted**. Context: ADR 4231 (the sixth write verb), ADR 0860 (the write
side's corpus walk), the `vfs_write` fuzz target; record 2449 left both without the verb.

**The walk.** `crates/pdf-vfs/tests/write_corpus.rs` gains a sixth verb, **replace**: the same
one-page document every insertion carries, copied onto `pages/0001.pdf` through
`Vfs::create_replacing` — the call both faces make for an overwrite. It is held to what the other
verbs are held to — §7.5.6's prefix read off the file, the document re-opening at the page count
the edit stated (one in place of one, so the count is unchanged), the listing, the deletion's §7.5.6
sentence, the carried page drawing as it drew alone and every page after it drawing as it did — and
to the claim only this verb makes: **one update**. §7.5.5 ends every update with `startxref`, so the
bytes one commit appends name exactly one; a deletion followed by an insertion would name two. The
count is a new column, `not_one_update`, and an entry fails the walk.

**The fuzz target.** `fuzz/fuzz_targets/vfs_write.rs` takes the verb byte modulo seven, and the
seventh is a replacement of a listed page (or of the name one past them, which is an append). A
committed `ReplacePage` must have reached the backing as one commit — the backing now counts them —
and must leave the listing's pages less one plus every page of the copied document, where the tree
can count the copy's pages itself. `fuzz/seed_vfs_write.py` frames each seed document a seventh way,
the next document copied onto a page.

**The walk's own threads.** Its first run with the sixth verb aborted on a stack overflow, and
`gdb` placed it outside every verb: a rayon thread waiting in `draw` for a render's nested work ran
the pool's next queued *document* on top of its frame, seventy documents deep — the hazard ADR 3941
names, which `read_corpus.rs` had already left the pool for and this walk had not. The documents now
run on `pdf_model::own_threads::map`'s threads, which block where a pool thread would stack, so the
depth is one document per thread whatever the verbs cost.

**Rejected.** Counting `%%EOF` markers in the fuzz target as the walk counts `startxref`: fuzzed
bytes copied into a page can carry either keyword in a stream, and the commit count is the property
itself rather than a reading of its trace.
