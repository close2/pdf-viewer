# 4376 — The file-system face refuses a copied document that opened only by §C.4's rebuild

Session 2512. Status: **accepted**. Context: review 2472 finding T02; RFC 0003 section 5.4 (the
flush is the commit point); A1532 and ADRs 4231/4232 (an overwrite of a page replaces it);
ISO 32000-2 §C.4 and §7.5.6.

`commit.rs` rested on the sentence "A truncated PDF copied into pages/ does not open". It does
open. `pdf-syntax` rebuilds a table it cannot use from the objects' own headers
(`Document::was_recovered`) and finds whatever pages had arrived. The FUSE face commits on every
`flush`, and the kernel flushes a killed writer's descriptors. So a `cp` onto `pages/0004.pdf`
that stopped after a page had arrived replaced page 4 with the recovered pages, and the only
notice was a warning no `cp` prints. A write at a non-zero offset into a fresh handle, which an
open that never truncates makes, is zero-filled in front, and the review held that it reaches the same rebuild.

**Decision.** The worker opens the copied document before an `InsertPages` or a `ReplacePage`. If
it opened only by the rebuild, the write is refused (`WorkerError::Refused`, `EIO` at `close(2)`)
with a sentence that names §C.4, and the document is unchanged. `commit.rs` now states this.

**What this reverses.** Since session 906, `a_write.rs` held that an insertion of a cut-short copy
goes ahead and names the recovery (`a_copy_cut_short_is_recovered_and_says_so`). That session's
reason was that refusing would also refuse a damaged file somebody meant to insert. The reason
still stands, but it belongs to the command line. On the face the recovery was said to nobody,
and an insertion is what a replacement was before ADR 4231. The test is now
`a_copy_cut_short_is_refused_by_name`.

**Why at the face and not in `update`.** The command line's `--insert` names a file a person
holds. Refusing a file this reader can read would decide for them, so there it stays a warning
(`report_recovered`). The face receives a copy that may have stopped part-way. Nothing tells a
cut-short copy from a damaged original, and a replacement takes the person's page out of the
tree.

**Why no separate gap check, against the review.** The review says a whole source written at
offset 4096 is read only by the rebuild, and asks for it to be refused. It is not read that way.
§7.5.2 says offsets "shall be calculated from the PERCENT SIGN", and its NOTE 1 allows bytes in
front of the header. `pdf-syntax` reads the chain from the header (ADR 2960), so the document
behind the zeros opens whole, and replacing the page with it is what the copy asked for. A copy
behind a gap that was cut short is still refused by the rebuild check.
`a_copy_written_past_a_gap_is_refused_only_where_it_is_cut_short` tests both cases.

**Cost.** One extra open of the copied document per page write on the face. Not on the launch or
turn path.
