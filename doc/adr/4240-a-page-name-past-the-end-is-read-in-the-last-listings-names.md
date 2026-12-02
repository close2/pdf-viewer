# 4240 — A page name past the end is read in the last listing's names

Session 2451. Status: **accepted**. Context: the owner's A1404 (2026-11-29) and A1532 (2026-12-01);
RFC 0003 section 5.2; ADRs 4052, 4231.

**What was wrong.** Between listings the names under `pages/` are bound to the pages a listing
showed (A1404), and a name this mount deleted "is a tombstone that answers `ENOENT` to every verb".
`Vfs::create` did not read the binding at all: it read every page name as a position. So after
`rm pages/0006.pdf` from a listing of six, `cp new.pdf pages/0006.pdf` was one past the five pages
left and appended — and the appended page then had no name, because `0006.pdf` was still a
tombstone to a read. Before the end the same create was a positional insertion through a tombstone,
the "shifting onto the next page" A1404 rules out. And after `rm pages/0002.pdf` no name appended
through either face: `0006.pdf` held a page, so a face replaced it or answered `EEXIST`, and
`0007.pdf` was past one-past-the-end.

**The decision.** While a binding is in force, a create in `pages/` reads its name in the listing's
names (`Vfs::locate_for_create`):

- a name bound to a page is positional, as section 5.2 makes an insertion — unchanged;
- a **tombstone is `ENOENT`**, to a create as to every other verb, past the end or not, because
  A1404's answer says the deleted name returns `ENOENT` "rather than shifting onto the next page";
- the **name after the last one the binding holds appends**, at the position after the last page,
  and that name then answers to the appended page — every page appended past the last takes the
  next names in order, so no page a mount wrote is nameless and no page answers to two names;
- a name further out is `ENOENT`: no listing showed it and no append took it.

`consult` with `Verb::Write` and `create_replacing` read it the same way, so the question, the
create and the overwrite give one answer for each name. With no binding in force — after a listing,
or a foreign edit — the names are positions and nothing changes.

**Through the faces.** FUSE's `create` and KIO's `quorra_vfs_create` both reach `Vfs::create`, so
both now answer `ENOENT` for the tombstone (`crates/pdf-fuse/tests/a_face.rs`; the C program's
`create a deleted name`). In practice a file manager re-lists on the change notification and ends
the binding first; what this decides is a script's `rm` then `cp` before any `ls`.

**Rejected.** Letting a create of a tombstone append and bind the name to the new page: it would be
a deletion followed by an insertion under one name, two updates where A1532 made a replacement one,
and it contradicts A1404's "every verb" for no case a person reaches through a listing.
