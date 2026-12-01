# 2428 — The toolkit windows reach every edit the core offers, and take a dropped file

A fix round on main at `fed040e9a`, in the worktree `pdf-viewer-lane3`. It took the last two
findings of review 2392, Q08 and Q12. Both were still open at HEAD. ADRs 4147 to 4149 record the
decisions.

- **Q08, files (ADR 4147).** No window sent `Edit::Attach` or `Edit::Detach`. Three Edit entries
  (`Does::Files`) now put up the window's own dialogue: a file chooser, or the list of attached
  names. `viewer_host::attaching` reads the chosen file and builds each edit. A file for a page
  waits for the next press.
- **Q08, free text (ADR 4148).** `t` refused in both windows. `viewer_host::Annotating` is now the
  shared drag. The release sends `Edit::FreeText`, and `Query::FreeTextAt` finds the annotation for
  the editor. The editor is `QInputDialog::getMultiLineText` or a `GtkTextView`. A later press on
  the annotation opens it again. **What is not built:** a caret on the page. That would need the
  annotation's laid-out lines from the core, and no `Query` answers them. `doc/todo/30` says so.
- **Q12 (ADR 4149).** No window took a drop. `viewer_host::dropped` is the one rule: a local
  `file:` URI or an absolute path goes to `Arrivals` and `open_chosen`, and anything else is refused
  by name. The reader never fetches a dropped URL. Qt overrides `dragEnterEvent` and `dropEvent`,
  GTK has a `DropTarget`, and `quorra` takes winit's `DroppedFile` through `dropped_path`.

Tests: Qt `reaches_every_edit` (four), the offscreen `window_checks` drop, three GTK
`chrome_tests` under Xvfb, and the `menu`, `attaching` and `dropping` unit tests. The Q08 tests did
not compile at HEAD, because no host method produced those edits. For the drop check, planting a
`dragEnterEvent` that does not accept failed it with "a dragged web address was not offered the
drop". Planting the removal of `setAcceptDrops` did not fail it, because `QMainWindow` already
accepts drops. `tools/drive-windows.sh` was not run, because python3 has no `pikepdf`.

Ledger: no row moved. 12.5.6.6, 12.5.6.15, 7.11.4 and 7.11.4.1 remain `implemented`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p viewer-host -p viewer-qt -p
viewer-gtk -p viewer-ui -p viewer-ffi -p viewer-confined -p viewer-device`.
`pdf-sandbox --bins` 0. Nextest `--lib --bins --tests` of the same set under `xvfb-run -a` 0: 1161
passed, none failed, against an empty `expected-failures-current.json`. Rustdoc `-D warnings
--document-private-items` of the four touched crates 0. `fuzz` is not owed, because it depends on
no viewer crate. `cargo test -p conformance` 0 once `dropping.rs` cited the RFCs as "section N"
rather than with `§`.
