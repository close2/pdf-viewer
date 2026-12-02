# 4231 — An overwrite of a page replaces it, in one update

Session 2449. Status: **accepted**. Context: the owner's A1532 (2026-12-01, "agreed"), answering
Q1532; review 2395 finding F15; RFC 0003 section 5.2 as amended; ADRs 0854, 4052, 4155.

**The decision.** RFC 0003 section 5.2 gains a sixth write verb: an overwrite of an existing
`pages/NNNN.pdf` replaces that page with every page of the copied document. It is
`pdf_vfs::layout::Write::ReplacePage`, asked of the worker as `Query::ReplacePage` (wire kind 18)
and computed by `pdf_transform::update::Edit::ReplacePage` — through the confined worker, exactly
as the other five verbs are, and committed by the same `apply_update`, so §7.5.6's prefix is
checked by the broker and a crash mid-write leaves nothing (ADRs 4207 to 4209 hold unchanged).

**One update, not two.** The edit takes the victim's entry in its parent's `/Kids` and splices the
carried block into that slot, moves Table 30's `/Count` on that node and every ancestor by the
pages carried less one, rebuilds §12.4.2's labels over the new list, and frees the victim as a
deletion does, with the deletion's §7.5.6 warning. The parent never empties, so no node leaves the
tree. A deletion followed by an insertion would be two appended sections and a document whose
middle revision has a page missing, which is not what the person asked for.

**Who asks for it.** No layout row states it: a row is a shape, and "the name holds a page and
the caller asked to replace it" is a fact about the moment. `Vfs::create_replacing` is where it
is decided — a page name the last listing bound to a page that exists (A1404, read through the
binding as a deletion is) stages a replacement; a tombstone is `ENOENT`; a name past every page
and every other row mean what `Vfs::create` makes them mean. `Vfs::create` itself is unchanged:
a plain create in `pages/` is still a positional insertion.

**The names after it.** The first carried page answers to the replaced page's name, and every
name after it moves on by the pages carried less one, until the next listing renumbers.

**What it costs.** A middle insertion through a face is no longer a copy onto an existing name;
both faces reach the core's `create` only for a new name, which in `pages/` is one past the last
page. A1532 accepts that, and says a middle insertion, if one is wanted, takes a name that does
not collide. A replacement filed once and written to again is refused as an insertion is (ADR
4136): filing it again would replace the first carried page.

**Rejected.** A layout column `on_overwrite`: it would change `quorra_vfs_write_meaning`'s two
answers for one value that only one row has. Rebasing a staged replacement across our own commit:
the name is a position, as an insertion's is, so it stays `ESTALE`.

ADR 4241 answers the question this column would have answered through a second call, leaving `quorra_vfs_write_meaning` as it is; ADR 4240 reads a name past the end in the last listing's names.
