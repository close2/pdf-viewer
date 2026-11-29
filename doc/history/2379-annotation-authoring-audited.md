# 2379 — Annotation authoring, audited: adding, editing and saving markup

A read-only round on main at `0554e750a`, worked in the worktree `pdf-viewer-audit5`. It built
nothing. It audited what a reader adds to a document and what a save writes for it: the
dictionary each tool creates against its table, `/NM`, `/M` and `/CreationDate`, the author, FDF
and XFDF replies, popups, retyping an annotation the file states, usage rights, and whether the
incremental update holds only what changed. The review is
`doc/reviews/2379-annotation-authoring-audit.md`. Its findings are in
`doc/reviews/2379-annotation-authoring-audit/findings.json`: 10 findings, 1 high, 4 medium and
5 low.

- **N01.** A retyped note or free text annotation keeps its old `/RC`. Other readers show the old
  text, and the file states two texts for one annotation.
- **N02 to N04.** Imported comments: `/NM` is not kept unique on its page, the save stamps its time
  over the comment's own `/M`, and an imported note has no window until a save and a reopen.
- **N05.** Placing a text note, replying, setting a review state, deleting and moving are unbuilt,
  and nothing plans them.
- **N06 to N10.** Low: 1.7-form dates in 2.0 files, no `/CreationDate` or `/NM` on a person's
  annotation, a script's annotation change not counted against `/UR3`, a stale enumeration doc,
  and an unprinted attachment icon.

Two owner questions were asked: Q1346 (whether a host states an author name for `/T`) and
Q1347 (what an import does with a colliding `/NM`). Reviews 2332 and 2367, and the audits from
2307 to 2375, were checked for overlap and not filed again. No subagent was used.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
