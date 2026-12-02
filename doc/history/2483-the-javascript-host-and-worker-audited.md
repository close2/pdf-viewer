# 2483 — The JavaScript host and its worker audited

2026-12-02, worktree `pdf-viewer-audit`, on main at `d3969a7ca`. A read-only audit of `pdf-script` and
`pdf-script-worker`, read as a hostile document's script would probe them, against RFC 0008, A193 and
Adobe's API reference at `dc-acrobat-sdk-docs` `ab3b42a7`.

Review: `doc/reviews/2483-javascript-host-and-worker-audit.md`. Its findings are in
`doc/reviews/2483-javascript-host-and-worker-audit/findings.json` (`2483-J01` to `J08`: 1 high,
4 medium, 3 low).

- **J01 (high).** Timers have no sequence budget and recur without end. 64 intervals of 16 ms at
  100 ms each hold quorra's event-loop thread 6.4 s at every tick.
- **J02.** The `/F` walk (`refresh_formatted`) has no sequence budget, against ADR 3469.
- **J03.** Every run reads local time as UTC: the worker's host passes offset 0.
- **J04.** `console.println` lines and thrown values reach the terminal unescaped, beside 2385-W03.
- **J05.** `JSON.parse` enters Boa's recursive parser unscreened: a lost worker, not a typed stop.
- **J06.** The public in-process `Engine` waits with no deadline.
- **J07.** Timer expressions fill the held-script tables with no eviction.
- **J08.** `printd`'s XFA picture argument is refused for a reason the tree no longer bears out.

What holds: the reach (Tier 2 refused by name, one realm per document, `global` in memory, nothing
mutating the document); the four levels with `off` the default in one place; the per-run budgets
and the 250 ms kill; `printf`, `printx`, `printd` and `scand` against the reference; and the
commit's K, V, C, F order. Not read: `choices`, `annotations`, `bookmarks`, `window`, the form realm
and the wire codecs (earlier reviews), and the bodies of `aform`'s number and date. No subagent was
used.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code: it added one review, its findings file and this record. No gate ran (0 of 0).
