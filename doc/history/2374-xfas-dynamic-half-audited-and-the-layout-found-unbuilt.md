# 2374 — XFA's dynamic half audited against XFA 3.3, and the layout found unbuilt

A read-only round on main at `82fb721b5`, worked in the worktree `pdf-viewer-audit5`. It built
nothing. Its brief asked for an audit of the dynamic half built since review 2318: binding, `occur`,
layout, pagination, `keep`, text measurement, the authoring line and the generated-page statement.
The review is `doc/reviews/2374-xfa-layout-audit.md`. Its findings are in
`doc/reviews/2374-xfa-layout-audit/findings.json`: 6 findings, none high, 3 medium and 3 low.

- **The premise.** No XFA code has landed since 2318, and no layout processor exists on main
  (`doc/todo/78` §3 and §4). Layout, pagination, `keep`, widows and orphans, and text measurement
  have nothing to audit. The authoring line holds because no page is generated. The window's
  statement correctly says that pages are not generated.
- **L01, L02.** A `dataRef` binds a node of any kind, where page 199 asks for the appropriate type.
  A bare reference is read as `$.` rather than by page 114's upward search, and an unresolved one
  stays unbound silently.
- **L03.** Step 3's attribute match and page 199's node creation are reached without the
  `Declined` entry that ADR 3917 promises.
- **L04 to L06.** Low: the sibling match is built but labelled an ancestor match and listed as
  owed. Data with no record drops its globals. `presence` is not inherited, and an inactive
  container's `initialize` counts as unrun.

2318-X01 to X18 were checked for overlap. L03 stands beside X05, and the `is_group` point beside X08.
No subagent was used, and no owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
