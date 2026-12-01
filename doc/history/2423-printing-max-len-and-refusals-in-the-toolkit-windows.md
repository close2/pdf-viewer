# 2423 — A printed page draws off the toolkit's thread, /MaxLen counts characters in Qt, and a launch's refusals reach the window

A fix round on main at `731e88efa`, in the worktree `pdf-viewer-lane3`. It took three open findings
of review 2392 (Q04, Q06, Q09), each with a test first. ADRs 4127 to 4129 record the decisions.

- **Q04, printing (ADR 4127).** `viewer_host::printing::SheetDrawing` draws a printed page on a
  thread of its own under a `pdf_render::Interrupt`. `PrintingPage` adds the reports both windows
  shared. Qt's print loop turns the window's loop while a page draws, under a window-modal
  `QProgressDialog` whose Cancel stops the job. GTK defers the page
  (`gtk_print_operation_set_defer_drawing`), paints it from a timeout, and Escape stops the job.
  Test `printing::sheet_drawing::tests::a_sheet_past_its_budget_is_stopped_from_the_toolkits_thread`:
  before, no driver existed and `print_page` blocked until the page was drawn. Test
  `a_print_job_stopped_by_the_reader_says_where_it_stopped` drives Qt's start, stop and finish.
- **Q06, /MaxLen (ADR 4128).** Qt's one-line and password entries cut with a `QValidator` in code
  points rather than `setMaxLength`'s UTF-16 units. The offscreen `window_checks` failed first with
  "😀\u{FFFD}" for three U+1F600 under `/MaxLen 3`. `no_entry_counts_max_len_in_utf16_units` keeps
  `setMaxLength` out of `window.cpp`.
- **Q09, launch refusals (ADR 4129).** `Refusals::Terminal` became `Refusals::Held`. The join says
  each refusal through the window's `say`, after the open's own sentences.
  `launch_refusals::a_named_directorys_refusal_is_said_in_the_window` failed first: the status
  line read the page-layout sentence.

Ledger: 12.7.5.3 and 8.11.4.5 remain `implemented`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p viewer-host -p viewer-qt -p
viewer-gtk` with the reverse dependents `viewer-ffi`, `viewer-confined`, `viewer-device` and
`viewer-ui`; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the same set under `xvfb-run
-a` 0 (1133 passed, no failure against `expected-failures-current.json`); rustdoc `-D warnings
--document-private-items` of the three touched crates 0; `fuzz` `cargo check --bins` 0; `cargo test
-p conformance` 0 once this paragraph stated the gates. The counted launch (`tools/state.sh launch`)
0: 37 figures banded, 0 outside. `tools/drive-windows.sh` did not start: this VM's python3 has no
`pikepdf`, which the fixtures need.
