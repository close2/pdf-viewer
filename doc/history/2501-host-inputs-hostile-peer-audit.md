# 2501 — The host's own inputs audited for what a hostile peer can make the viewer do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `98f9b4f7e`. A read-only audit
of what the viewer process takes from outside the document. It read dropped files, fragments, the
command line, the preferences, revocation fetches and their replies, forwarded opens, and the C
ABI against CLAUDE.md principle 3 and review 2498's shapes.

Review: `doc/reviews/2501-host-inputs-hostile-peer-audit.md`. Findings:
`doc/reviews/2501-host-inputs-hostile-peer-audit/findings.json` (`2501-I01` to `I11`: 3 medium,
8 low). The medium ones:

- a revocation fetch starts one thread per location, with no cap and no deduplication across
  certificates;
- viewer-gtk's `say` and quorra's notes print document and host-input text without the shared
  escape that viewer-qt uses;
- the C ABI reserves the caller's count before refusing it, and does not check slice lengths
  against `isize::MAX`.

What holds: no open is forwarded between processes, no preferences file exists, network replies
are bounded in size, time and redirects, a dropped URL is refused, embedded names are cleaned,
no fragment or document turns on a port, and every ABI pointer is null-checked.

Three Sonnet censuses were run (the ABI's 408 entry points, the fragment's flow, and the print and
title sites). Their leads were re-read before filing. Findings of 2307, 2313, 2385, 2393, 2466,
2470, 2473 and 2497 to 2500 were not re-filed.

Question Q1755 was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
