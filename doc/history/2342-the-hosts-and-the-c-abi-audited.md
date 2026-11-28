# 2342 — The platform hosts and the C ABI, audited

A read-only round on main at `c548d828a` that built nothing, worked in the worktree
`pdf-viewer-audit5`. It audited the C ABI (`viewer-ffi`, `pdf-vfs-ffi`, both headers), the Qt,
GTK and WinUI 3 hosts and `viewer-host`'s shared reaction and policy against principles 1 to 4,
A501, A1128 and ADR 2125. The review is `doc/reviews/2342-hosts-and-abi-audit.md`, and its
findings are in `doc/reviews/2342-hosts-and-abi-audit/findings.json`: 9 findings, none high, 2
medium and 7 low.

- **H01.** The WinUI window draws every page on the processor and its title does not say so.
- **H02.** `/HideWindowUI` or full screen hides the status line in all three hosts, and with it
  every refusal, warning and repair; on Windows they reach no console either.
- **H03, H04.** WinUI drops BEEP and STRIP, and cannot find or open a file, while RFC 0010 calls
  step N3a written.
- **H05.** A save replaces an existing `.edited.pdf` without a question.
- **H06 to H09.** The header states few entry points' statuses; signatures and struct layouts are
  untested; the stated defaults omit ENFORCE's warn; three comments state wrong counts or orders.
- **What holds.** Null checks and buffer guards at every entry point, no callbacks, preparations
  matched by `Arc` identity, the three ABI descriptions in agreement, the four levels in every
  host's menu, and nothing eager in the toolkit launches.

Reviews 2307 to 2340 were checked for overlap; two more sites of 2313-S12 are recorded in the
review under that finding rather than filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
