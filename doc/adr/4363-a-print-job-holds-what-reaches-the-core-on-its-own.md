# 4363 — A print job holds what reaches the core on its own, and keeps the document in front

Session 2510. Status: **accepted**. Context: ADR 4351 (the GTK window holds a person's inputs
while it prints) and its record's "left" item; review 2473 finding W01; ISO 32000-2 §8.11.4.5 and
§12.6.3; ADR 2300 (a hidden window's clock is parked).

The owner, 2026-12-03: "be extra careful that what we print is correct". One printed job is one
state of the document: §8.11.4.5's `Print` event is applied at the grant and its changes "persist
only for the duration of the print operation". ADR 4351 held what a person does in the GTK window.
Three things still reached the core mid-job without a person, in every window: a timer's tick (a
script's timer, a form clip's frame, §12.4.4.1's `/Dur`), a server's form data
(`Command::Respond`) and XFA's `postSubmit` (`Command::Unanswered`). On main a tick of 5 000 ms
during a job ran a timer that turned the page, and an import changed the fields being printed
(`viewer-core/tests/script_timers.rs`). The C window let a tab be chosen or closed and a file open
beside the printed one, and its caller prints what the screen shows.

**Decision.**

1. **The core holds them, because the core is the one place every window shares** — GTK, Qt, the
   C window, the confined worker and a bare C ABI caller. `Viewer::held_by_the_print` runs before
   any command while a document is in print intent. It drops a `Tick`, and `Query::TimerDue` says
   none is owed, so no host arms a timer: the job's time is not told to a timer, as a hidden
   window's is not (ADR 2300), and each one resumes where it stood. It keeps a `Respond` or an
   `Unanswered`, says that it waits, and carries it out in arrival order once the job ends: a
   server's answer that was dropped would be lost.
2. **`Printing::Finish` ends every document's print intent**, not only the focused one's, so a
   job whose window let the focus move still reverts.
3. **The shared window state knows the job.** `WindowState::printing` is set by the shared
   reaction to `Event::Printing` and cleared by `NativeWindow::finish_the_print`. The shared
   `open_the_next` lets an arrival wait while it stands, for every window. GTK and Qt read it in
   place of their own flags. The C window refuses a tab chosen or closed while it stands, and says
   so (`viewer_host::printing::HELD`).

**Why not hold every command in the core.** Only a host knows which command is a person's input,
and the C window's and Qt's preview let a person page through what will print. A core that
deferred `Focus` or `Open` would disagree with a host's own tabs.

**Not changed.** Qt holds a person's inputs with `busy_` while pages draw, and `QPrintDialog`'s
modality while it is up. The quorra window (`viewer-ui`, also the confined one) has a preview and
no printer; points 1 and 2 cover it.

**Cost.** One vector and one comparison per command. Neither is on the launch or turn path:
`printing()` walks the open documents only while a command is handled, and nothing is held unless
a job runs.
