# 2370 — Tagged structure and its writers, audited against §14.7, §14.8 and Annex L

A read-only round on main at `1770b6cff`, worked in the worktree `pdf-viewer-audit6`. It built
nothing. It audited how `pdf-model` reads a structure tree (the parent tree, the four `/K` kinds,
`/Pg`, the role-map walk) and how every writer that rewrites one leaves it: `split`, `merge`,
`pages`, `update`, redaction and the archive conversion's appended page. The review is
`doc/reviews/2370-structure-tree-audit.md`. Its findings are in
`doc/reviews/2370-structure-tree-audit/findings.json`: 13 findings, 1 high, 7 medium and 5 low.

- **T01.** A form XObject's `/StructParents` is never renumbered by the carry, so after a split
  or merge it names another page's parent-tree array or nothing.
- **T02.** A duplicated page's annotation copies keep the source's `/StructParent`.
- **T03, T04.** Annex L's single root `Document`: `merge` with mixed sources and the archive's
  appended `Part` each leave a second root child, and the wrapper reorders the root's `/K`.
- **T05, T06.** Redaction keeps an `OBJR` to a nulled annotation. `DeletePage` leaves the tree
  describing the deleted page.
- **T07, T08.** `split` keeps `/Headers` naming dropped header cells. A `/RoleMap` collision
  retypes the second source's elements where a rename was available.
- **T09 to T13.** Low: a misleading drop reason, `/RoleMap` reaching the archive's elements, a
  form's MCIDs read against the page's array, a one-directional test oracle, and a page key
  naming no entry.

Reviews 2038, 2229, 2324, 2325 and 2335 were checked for overlap. 2335-J05 and J07 stand beside T01
and T06 and are not filed again. No subagent was used, and no owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
