# 2623 — The confined window shows the panels of one answer and opens a file a document names

2026-12-08, `pdf-viewer-lane5`, branch `round-2623` on round 2620 over main `1100c7ff4`.

- **Panels (ADR 5189)**: `viewer_host::panel::rows(tab, &dyn Answering)` is the rows of the four
  panels whose whole content is one answer — §12.3.3's outline, §8.11.4.3's layers, §12.4.3's
  threads, §14.3.3's properties; the in-process window reads its contents, layers and threads
  panels through it, and the confined window all four over `Heard`. The panel's key (`o`) shows
  the in-process window's notebook (`host::panel_notebook`, now shared) and asks the four with the
  next exchange (`Batch::panels`), never before; a press on a row sends `Command::Activate` or
  `Command::SetGroup` to the worker, a turned layer asking again.
- **`Event::NeedsFile` (ADR 5190)**: routed by `under_remote_documents`, decided by
  `viewer_host::remote` and `policy::importing` at `--remote-documents` and the import level
  (`Confining` gained both), resolved against the document's directory; this process reads the
  file and the worker gets `Command::Supply`. No `Command::Beside`: the second document replaces
  the tab's in its worker and the tab names it.
- **Tests** beside the in-process viewer: the four panels' rows equal its rows and the outline
  item turns both to page two; a remote go-to at `open` shows the named file at its page two of
  three and the tab names it; at `refuse` the in-process sentence is said and nothing moves.
  Planted: the panels' answers not asked, and the bytes not supplied — each failed its test.
- **Not reached**: accessibility and printing; `doc/todo/15` row 1 now lists them first, with the
  miniatures, the files panel, a launched non-PDF's hand-over and an import fetched from a URL.

**Gates.** Over `viewer-confined viewer-host viewer-gtk viewer-qt viewer-ffi viewer-ui`: fmt 0,
clippy `-D warnings --all-targets` 0 (after the fix below); gnu lint 0; `pdf-sandbox`,
`pdf-media-worker`, `pdf-transform` and the six crates' bins 0; nextest `-j 8` under `xvfb-run -a`
1 240 of 1 242 at load average 113: `saving::the_first_stating_save_asks_once_through_the_worker`
aborted on a leave delivered while the window was borrowed (fixed: the leave is taken only when
the window is free), and `a_worker_killed_mid_page_is_replaced_at_the_readers_view` hit its
two-minute bound (alone 60 s, its history 46–110 s); viewer-gtk's nextest again 103 of 104, the
same test at the bound; `cargo test -p viewer-gtk --lib` 91 of 91 twice; rustdoc private of
viewer-host and viewer-gtk 0; conformance 0 after this paragraph.

**Trap.** `struct_excessive_bools` counts a window's flags: a fourth `bool` on `ConfinedWindow`
failed clippy, and the panels' state became its own struct (`panels::Side`).

**Left, in order.** (1) Accessibility, then printing, then the miniatures and the files panel,
the launched hand-over and the import's fetch. (2) Media, scripts, the archival conversion and a
copy encrypted afresh. Then `--confined` as the default, and `viewer-qt` on the same seams.
