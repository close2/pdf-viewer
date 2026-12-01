# 4135 — A listed name is claimed by its spelling, not by its place

Session 2425. Status: **accepted**. Context: review 2395 finding F12; RFC 0003 section 4; ADR 4051.

`attachments/` lists each embedded file under the document's own name with the characters a
directory cannot hold replaced by `_`, and where two files would then share a name the later is
listed with `~N` (RFC 0003 section 4). "Later" was the inventory's order, and the inventory begins
with §7.7.4's tree, whose keys §7.9.6 sorts. So a foreign update adding the key `a/b` put it
before `a_b`; the name `a_b` passed from the file the document spells `a_b` to the newcomer, and a
script that read or deleted by the name it had listed reached the other file.

A plain name is now claimed in this order: a name the document spells exactly before one that
replacement made; then by the document's own name, so two replaced spellings are ordered by what
they replaced; and only last by the inventory's place. The listing itself keeps the inventory's
order — only who claims which name changed.

What this does not settle, and why: two files the document names *identically* (a tree key and an
annotation's `/UF`, or two annotations) differ in nothing but their place, so the place still
decides between them, and an edit that adds such a file earlier in the document can move a
suffix. The tree cannot hold two equal keys, so the tree's file always keeps the plain name. A
mount-lifetime memory of names, as `pages/` keeps under A1404, would cover that last case for one
mount and give two mounts two answers; a rule that is a function of the document alone was
preferred.
