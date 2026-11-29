# 2394 — The reference window audited

A read-only round on main at `7c762306c`. I worked in the worktree `pdf-viewer-audit6`. It built
nothing and fixed nothing. It read the `quorra` and `quorra-confined` binaries: the event loop and
what runs on it, bring-up and device adoption, the title, the wheel and the keys, and the
swapchain states. It read them against principle 2's launch rules and ADRs 1811, 1831, 2274, 2360,
2664, 2675 and 3984. The review is `doc/reviews/2394-quorra-window-audit.md`, and its findings are
in `doc/reviews/2394-quorra-window-audit/findings.json`: 11 findings, 5 medium and 6 low.

- **U01.** Two title composers overwrite each other, and the incomplete count is lost on the next
  edit.
- **U02.** A window with no device says so only on the terminal.
- **U03.** A frame neither lane drew is titled "drawn on the processor".
- **U04.** A link, outline row, find hit, scroll or zoom that brings on an unread page reads it on
  the loop thread.
- **U05.** The window drive runs every window on the shared card, unpinned and unlocked.
- **U06–U11.** `/CenterWindow` on Wayland is silent; `quorra`'s wheel is off the shared row;
  `quorra-confined`'s keys, wheel and swapchain mapping are copies of their own; `quorra-confined`
  drops `Dirty`; no `pre_present_notify`; and the instance join is an `expect`.

Held: the launch path waits for no warmth, no shipped path takes the GPU lock, and the clock
gates' holds are ADR 2664's shape. No subagent was used, and no owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
