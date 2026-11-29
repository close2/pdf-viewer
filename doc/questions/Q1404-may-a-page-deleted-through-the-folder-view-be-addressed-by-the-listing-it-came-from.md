# Q1404 — May a page deleted through the folder view be addressed by the listing it came from?

Source: round 2395, `doc/reviews/2395-vfs-audit.md` findings F03 and F05. RFC 0003, which the owner
approved on 2026-09-03, states the two rules this question would change.

## What the audit found

- RFC 0003 section 5.2: "Ordinal names are **positions, not identities** ... after any write, the
  next listing renumbers. A file manager showing a stale listing sees it refreshed by the change
  notification." A file manager deletes a selection one name at a time, all from one listing. So
  selecting `pages/0002.pdf` and `pages/0005.pdf` in Dolphin deletes pages 2 and **6**. Selecting
  the whole folder deletes every other page, then fails. No notification can arrive inside one
  job, and the KIO worker sends none (F08). Section 5.3 already refuses `mv` within `pages/`
  because "a file manager's drag-reorder emits rename storms this tree cannot make atomic". A
  multi-select delete is the same storm.
- RFC 0003 section 4: "All names are ASCII". An embedded file's name is the document's own, and
  §7.11.3's `/UF` is a Unicode text string. The tree lists `Größe.txt` as `Größe.txt`, and then
  refuses that name when it is read (F05).

## The questions

1. **May a deletion address the page its name showed in the listing it came from?** Recommendation:
   names under `pages/` stay bound to the pages they named until the directory is listed again
   (per mount), so `rm 0002 0005` deletes the two pages the person saw. The renumbering happens at
   the next listing. Insertion stays positional, as section 5.2 says. The alternative is to refuse
   a second positional deletion until the directory is listed again, with a sentence that says
   why. *Meanwhile*: the fix round for F04 (the width bug) goes ahead, and nothing about deletion
   changes.
2. **May a name in the tree carry printable UTF-8?** Recommendation: yes, for names the document
   chose (attachments). Generated names stay ASCII. The section 4 sentence would then read "every
   name this program generates is ASCII". *Meanwhile*: nothing changes. Such files stay listed and
   unreadable, and F05 records it.
