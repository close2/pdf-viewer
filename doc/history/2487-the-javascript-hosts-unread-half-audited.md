# 2487 — The JavaScript host's unread half audited

2026-12-03, worktree `pdf-viewer-audit`, on main at `f87d2bfed`. This was a read-only audit of what
review 2483 left unread. It covered `pdf-script`'s choices, annotations, bookmarks, window and form
realm, the rest of the bridge, `depth.rs`, `guard.rs` and the wire codecs. It also covered
`pdf-script-worker`'s form conversation and form wire, and `pdf-model`'s AFNumber and AFDate. The
form realm was read against XFA 3.3 (`doc/md/XFA-3_3.md`).

Review: `doc/reviews/2487-javascript-hosts-unread-half-audit.md`. Its findings are in
`doc/reviews/2487-javascript-hosts-unread-half-audit/findings.json` (`2487-H01` to `H06`: 2 medium,
4 low).

- **H01.** `this.resolveNode` reads a relative expression as the container's children only.
  XFA 3.3 pages 107 and 108 give the current container the same search as `$xfa`.
- **H02.** A naked reference to a member of `this` (page 413) ends in a `ReferenceError`.
- **H03.** The container-number symbol is readable and redefinable through the proxy, and lists
  share it.
- **H04.** Values nested at run time recurse in Rust through `JSON.stringify`, `flat` and
  `toString`/`join`. No budget sees them, and J05's proposed fix does not reach them.
- **H05.** A form run's steps are rounded down to whole slices, and are 0 after a caught refusal.
- **H06.** Each annotation or layer write clones the whole list, and `setItems` is quadratic.

What holds: the reach through the window, the outline, annotations and choices, all of it
this document and this viewer. The form realm's questions are all checked by the host. Every wire
decoder bounds a length before it trusts it. RegExp's parser has its own depth bound of 256, so
J05 does not apply to it. AFNumber follows ECMA-262's number-to-string rule, and AFDate is linear
and refuses dates that do not exist. No subagent was used.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code. It added one review, its findings file and this record. No gate ran (0 of 0).
