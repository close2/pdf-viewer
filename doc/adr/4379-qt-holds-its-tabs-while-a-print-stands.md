# 4379 — Qt holds its tabs while a print stands, and the dialogue from its first question

Session 2512. Status: **accepted**. Context: ADR 4363 and record 2510's "left" items; the owner,
2026-12-03: "be extra careful that what we print is correct".

ADR 4363 made `WindowState::printing` shared and made the C window refuse a tab chosen or closed
while it stands. Qt did not. In Qt's standing preview, and between the grant and the queued
dialogue, a tab chosen, the next document or a close changed the document in front, and that is
the document the job prints. `runThePrintDialogue` took `busy_` only after `dialog.exec()` had
returned, so the dialogue's nested loop let any key or timer through to the host.

**Decision.**

1. `Host::holds_for_the_print` refuses `choose_document`, `NextDocument` and `close_document`
   while the print stands. It says `viewer_host::printing::HELD`, as the C window does, and asks
   for `QtUpdate::documents`, so the strip shows the focused tab again; `QTabWidget` had moved its
   own current tab before it asked.
2. `runThePrintDialogue` takes `Busy` before its first question to the host and holds it to the
   job's last word. If the window is already busy, the dialogue is queued again rather than
   nested.
3. `Busy` restores the value it found rather than clearing it. Otherwise a guard taken inside the
   dialogue's (`applyUpdates` reaching `syncDocuments`) would let the dialogue's guard go.

**Tests.** `print_holds_the_tabs.rs`: a tab chosen and a close during a standing print, then a tab
chosen after it; and a check of `window.cpp` that the guard comes before the dialogue's first
`host_->` call.

**Cost.** One comparison per tab command. Not on the launch or turn path.
