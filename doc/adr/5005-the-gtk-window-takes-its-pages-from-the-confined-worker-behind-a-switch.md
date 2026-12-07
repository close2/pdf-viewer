# 5005 — The GTK window takes its pages from the confined worker, behind `--confined`

Session 2600. Status: **accepted**. ADRs 0633, 0650, 0657, 0713, 0725, 0729, 0734, 0737; `doc/todo/15`,
`doc/todo/10` §5–§6.

## Context

`doc/todo/15`'s last item is moving the three established windows onto `viewer-confined`'s boundary.
`viewer-gtk` interprets in process: its `Host` holds `viewer_host::native_window::WindowState`, whose
`viewer` is a `viewer_core::Viewer`, and the `NativeWindow` trait the GTK, Qt and C windows share reads
that viewer in 29 places, the GTK host in 59 more. A `RenderRequest` carries the page's display list,
so the in-process viewer has interpreted a page before any host sees the request: there is no seam at
which pages alone could come from the worker while the rest stayed in process without the document
being parsed on this side anyway, and a window that parsed it on both sides would be confined in name
only.

## Decision

`quorra-gtk --confined document.pdf` opens `viewer_gtk::ConfinedWindow` instead of `Host`, and **this
process reads no byte of the document**: it opens the file's descriptor, and `Command::Open` carries
it to `pdf-view-worker` (ADR 0812). The window's scope is `quorra-confined`'s (ADR 0713) — open, turn,
scroll, zoom, report, abort — with these properties:

- **Both payload arms.** A page that crosses as pixels is put up as it came; one that crosses as marks
  is drawn by `render-cpu` on `viewer_host::drawing`'s interruptible thread, as `quorra-confined`'s
  software path draws it; a page the worker drew only as the window shows it is placed at its corner.
  An unchanged page's marks are not drawn again: the `Arc` identity survives the pipe (ADR 0725).
- **The exchange is on a thread of its own** (`confined::courier`). `Confined` is a blocking pipe, and
  on GTK's thread a slow page would hold the very loop the abort key arrives on. GTK's thread holds
  the `Canceller` and a channel; the courier sends one batch and asks the frame and the view after it.
  What the reader does while a batch is out is held and sent as the next batch, the newest `Resize`
  only.
- **Escape is the abort** (ADR 0729): `Canceller::cancel` kills the worker and `Drawing::abandon`
  raises the drawing thread's interrupt, and neither waits; the window takes no more commands and
  says why. A worker the reader ended is never restarted.
- **A worker that dies unasked is one page's breach** (ADR 0734): `viewer_confined::Resuming` decides,
  and a restart opens the file again and sends `Command::View` with the dead worker's last answered
  view (ADR 0737) — never the batch that was out when it died.
- **What it does not serve is said by name**: every event the worker's viewer raises that this window
  does not answer is named once on standard error, and an encrypted document stops with a sentence
  naming the missing prompt. Nothing is dropped silently.

**The switch is off by default.** The in-process window selects, finds, fills fields, annotates,
prints, follows links and publishes its structure to AT-SPI, and the confined one does none of these
yet (ADR 5006 lists each); a default that lost them would be a regression presented as a security fix,
which is the half-moved default the round's brief forbids. `doc/todo/10` §6's counting bounds stay as
they are: they relax only once every window is confined.

## Consequences

- The default launch is unchanged byte for byte: `--confined` is read before `Opening::start`, and
  nothing the default path runs was added to.
- The confined window's worker start (a spawn and the confinement's handshake) runs on the courier's
  thread beside GTK's own start, and `--trace=launch` prints it.
- Tests drive the window through GTK under `Xvfb`: both arms and a turn, Escape against a busy worker
  and against the drawing thread, and a worker killed with `SIGKILL` mid-page (`confined::tests`).
