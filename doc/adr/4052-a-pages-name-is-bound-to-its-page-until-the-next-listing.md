# 4052 — A `pages/` name is bound to its page until the next listing

Session 2403. Status: **accepted**. Context: review 2395 findings F03 and F04; the owner's answer
A1404; RFC 0003 section 5.2.

A file manager deletes a selection one name at a time from one listing. With ordinals read as
positions, `0002.pdf` then `0005.pdf` deleted pages 2 and 6. The owner's answer A1404 binds each
name under `pages/` to the page it named until `pages/` is listed again, per mount, tombstones a
deleted name (`ENOENT`) until then, and keeps insertion positional.

`page_names::PageNames` is that binding, kept in the mount's `Serving`: for each listed ordinal,
the page's position now, or none. It is **arithmetic on positions** rather than a record of page
objects, because the only edits that move a page between listings are this mount's own and each
says exactly what it moved — a deletion at `p` tombstones the name at `p` and moves the later ones
up; `n` pages inserted at `q` move every position from `q` on by `n`. A foreign edit ends the
binding, since no listing of this mount showed that document, and the names are its positions
again. A name the listing did not show is its position unless that position already has a
listed name, so a page appended since is readable and no page answers to two names.

The binding is applied once, at the verbs' entry (`open`, `stat`, `consult`, `remove`), by
rewriting the name to the positional path; validation, the cache key and the worker's question
below it see one spelling per page and never learn there was a binding. A listing of `pages/`
renumbers only when the generation it listed is still the one served.

F04 rode along: `path::ordinal` held a spelling to the *minimum* width, so `00001.pdf` in a
twelve-thousand-page document was listed and never resolved. It now reads any zero-padded spelling
at least that wide, and `inventory::spells` holds it to the document's own width.
