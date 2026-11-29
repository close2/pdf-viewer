# 2392 — The Qt host audited

A read-only round on main at `7c762306c`. I worked in the worktree `pdf-viewer-audit4`. It built
nothing and fixed nothing. It read `viewer-qt` (its Rust side and the C++ under `cpp/`) and the
`viewer-host` it shares. It looked at what a reader can reach, what the window says, and what the
C++ half of the boundary can do wrong. The review is `doc/reviews/2392-qt-host-audit.md`, and its
findings are in `doc/reviews/2392-qt-host-audit/findings.json`: 12 findings, 2 high, 8 medium
and 2 low.

- **Q01.** The file-select chooser keeps a raw widget pointer across a nested loop that can delete
  the widget, so it writes to freed memory.
- **Q02.** Document text in `Qt::AutoText` labels (status line, `/TU` tooltips, script dialogues)
  is read as HTML.
- **Q03.** Print reports are overwritten in the status label and never reach the terminal.
- **Q04.** Printed pages are drawn on the GUI thread with no interrupt.
- **Q05.** The right and middle buttons press the page.
- **Q06.** `/MaxLen` is counted in UTF-16 units in single-line controls.
- **Q07.** No window sends `NullFontSubstitute`.
- **Q08.** Free text, attach and detach cannot be reached.
- **Q09.** Launch refusals reach only the terminal.
- **Q10.** Single-letter keys are lost on a non-Latin layout, and they have no menu entries.
- **Q11.** The toolbar's accessible names are glyphs.
- **Q12.** No dropped files.

Held: the restriction menu's four levels, the device pixel ratio, GUI-thread-only Qt access, the
pixel-buffer checks outside 2364-D09, and IME and dead keys (Qt's own widgets). Not concluded:
whether the panels built on `Event::Opened` delay the first frame. One census (the core's
commands and edits against each window) was taken with `grep`. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
