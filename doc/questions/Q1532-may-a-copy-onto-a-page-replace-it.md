# Q1532 — May a copy onto an existing page replace it?

Source: review 2395 finding F15, ADR 4155.
Status: **open** — answered when `A1532-may-a-copy-onto-a-page-replace-it.md` exists beside this file.

## Why it needs the owner

RFC 0003 section 5.2 says a PDF copied to `pages/NNNN.pdf` inserts its pages there. KIO's `put`
contract says an existing name without the `Overwrite` flag is "already exists", and a file
manager asks "replace?" before repeating the copy with the flag. ADR 4155 follows KIO: without the
flag an existing page is `EEXIST`, and with it the overwrite is refused by name, because the
person consented to a replacement and the tree has no verb that replaces a page. The consequence
is that through Dolphin a page can be inserted only at one past the end. Restoring a middle
insertion means either a new core verb — replace page N with the copied document's pages, as one
§7.5.6 update through the confined worker, which is what the person's "replace" asked for — or a
departure from RFC 0003 section 5.2's names (an insertion spelled differently from a page).

## What the tree does meanwhile

ADR 4155's behaviour: `EEXIST`, then a refusal naming why. The FUSE face's `O_TRUNC` onto a page
still inserts and is unchanged.

## Recommendation

Build "replace page" as a sixth write meaning in `pdf-vfs` (`Write::ReplacePage` on an overwrite
of an existing `pages/NNNN.pdf`), used by both faces, so that "replace" does what it says and an
insertion stays a copy to a new position.
