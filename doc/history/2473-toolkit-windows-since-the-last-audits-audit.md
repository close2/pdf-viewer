# 2473 — The toolkit windows audited since the last audits

2026-12-02, worktree `pdf-viewer-audit`, on main at `433a265bb`. This was a read-only audit of what
changed in `viewer-ui` (`quorra`, `quorra-confined`), `viewer-qt` and `viewer-gtk` since
`a9e3fe024`, outside fixtures and tests. It read each window as a reader and as a host maintainer
would, for reports a window drops, work before page one, a window acting on the wrong document,
the GPU lock, threads, and parity between the windows.

Review: `doc/reviews/2473-toolkit-windows-since-the-last-audits-audit.md`, with findings
`2473-W01` to `W10` (1 high, 2 medium, 7 low).

- **W01.** GTK holds keys and menus while a printed page draws on its thread, and nothing else. A
  press, a tab, a drop or an arrival can move the focus mid-job, and `Printing::Finish` then ends
  nothing for the printed document, which stays in print intent.
- **W02, W03.** The free text editor and the fresh copy chooser answer into whatever document is
  focused at accept, and the chooser names no file. `quorra` and `quorra-confined` print the offer
  to the terminal though `quorra` has a question card.
- **W04 to W10.** `quorra` cannot attach a file; the confined window ignores a drop; GTK builds its
  command menu before page one, unmeasured; two GTK dialogue controls are unnamed for assistive
  technology; Qt loses a print refusal's reason and a drop while busy; an instrument holds the
  device through its sleeps.

Read-ahead stays off the launch path in all four windows, and no window holds the device around a
build or a wait. Already-filed findings (2470-V05, V13, V15; 2466-B01, B03; 2394-U08, U09) were not
filed again.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
