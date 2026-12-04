# 2522 — Every window converts to PDF/A in the transform worker, one at a time, and can stop it

2026-12-04, worked in the worktree `pdf-viewer-lane3`, on main at `066bc4af0`. The owner's
`doc/questions/A1751` (finding 2500-W01, Q1751 option 1). ADRs 4441 to 4444; ADR 1954 gained the
owner's line.

- `viewer_host::archiving::Converter` (new module `archiving/runner.rs`) starts
  `quorra-transform-worker` through `confined_transport::Host` and serves it with
  `pdf_transform::confined::serve` from a window-side `World`: the document is the window's
  `FileBytes`, the password the kept one, every output staged in memory and handed over only at
  `Sinks::commit`, every line the worker writes escaped (ADR 4040). The plan crosses as the
  command line (`archive --to … --profile …` or `--config …`), ADR 2140's wire form.
- One conversion per window (`NotStarted::Busy`), Shift+Escape (`WindowAct::StopArchive`,
  `QUORRA_ACT_STOP_ARCHIVE` 28) kills the worker and writes nothing, and a missing worker is
  `Asked::Unconfined` / `Pending::Unconfined`: only a yes runs `convert` in the window's process.
- GTK, Qt and the C library's window share it through `NativeWindow`; `quorra` through its
  dispatch; `quorra-confined` gained the conversion: `Command::Archive` crosses its pipe (kind 65)
  and the grant comes back without the bytes (event kind 35); the window converts the file it holds
  through the same worker, and offers no in-process fallback.
- Tests first: `viewer-host` `archiving::runner::tests` (the worker's pid is not the test's, a stop
  kills a never-greeting worker, the second start is refused, the missing worker's no and yes, the
  staged sinks); `viewer-gtk` and `viewer-qt` `archive_in_the_worker` (Shift+A starts a child,
  Shift+Escape stops it, nothing beside the document); `viewer-confined`'s wire round trips.
- Left: the C library's `quorra_archive` session call (not a window; it hands back the JSON) still
  converts on the calling thread; the confined window hands no password to the conversion; no
  window-level test drives the C window's or `quorra`'s Shift+A (they share the runner the tests
  drive).

**Gates.** fmt 0; clippy `-D warnings --all-targets` over viewer-host, viewer-confined, viewer-ui,
viewer-gtk, viewer-qt and viewer-ffi 0; nextest of the six `--lib --bins --tests` under
`xvfb-run -a` 0 (1120 passed, 7 skipped; the manifest expects no failure); rustdoc `-D warnings
--document-private-items` of the six 0; `fuzz` `cargo check --bins` 0; `cargo test -p conformance
--no-fail-fast` 0 after `git add -N`, its first run having failed on this record's missing gates
paragraph, a comment naming a round, and a refusal that read as naming a flag.
