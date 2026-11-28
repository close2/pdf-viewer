# 2325 — Tagged PDF audited against what a screen reader is told

A read-only round on main at `69ae222f4`. It built nothing. It followed §14.7 to §14.9's
statements from `pdf-model` through `viewer_core::Query::AccessibilityTree` and
`viewer-accessibility` to the AT-SPI bridge, the three Rust hosts and the WinUI host, against
`doc/md/`. The review is `doc/reviews/2325-accessibility-audit.md`, and its findings are in
`doc/reviews/2325-accessibility-audit/findings.json`: 14 findings, 4 high, 8 medium and 2 low.

- **The reading side is thorough**: the role map and namespaces, logical order with interleaving,
  `/Alt`, `/E`, `/ActualText`, `/Lang`, artifacts, tables, lists, and three distinct sentences for
  an empty page.
- **What goes wrong is mostly *when* and *what is reachable*.** Scroll and zoom do not republish,
  so an assistive technology's click lands where an element was (Y01). The tree's focus never
  leaves its root (Y03). Activation, commits and scripts do not republish (Y04). On an untagged
  page only widgets are offered, so no link can be followed (Y07). `/Alt` hides a field or link
  below it (Y06).
- **The WinUI host exposes no page to UI Automation** and prints no shortfall (Y02).
- Clause gaps: §14.9.3's `/Contents` "shall" is unread (Y08), a language change inside an element
  is dropped (Y09), read-only and required fields are not published (Y10), Table 366's `H` gets
  no level (Y11), and MathML is described as a defect (Y12).
- One owner question, Q1193: whether an untagged page may give its text in §14.8.2.5.1's page
  content order (Y14), which reopens a decided item in `doc/todo/31`.

Review 2038's accessibility groups and 2314-T11 were not re-filed. Y05 widens `doc/todo/31`'s
owed `MAX_NODES` entry to the other three cuts. Every finding was read in the code here; no
subagent was used.

**Gates.** None ran. The brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory. The round changed
documentation only: a review, its findings, one question and this record. No gate ran (0 of 0).
