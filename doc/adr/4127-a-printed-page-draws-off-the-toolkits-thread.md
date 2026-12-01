# 4127 — A printed page draws off the toolkit's thread, and the reader can stop it

Session 2423. Status: **accepted**. Context: review 2392 finding Q04; ADR 0668 (the screen's
drawing moved off the toolkit's thread); ADR 4045 (a print job's last word); principle 2 (latency)
and principle 3 (time budgets against pathological content).

Both toolkit hosts drew each printed page with `CpuRasterizer::new().rasterize` on the toolkit's
own thread, at the printer's resolution, with no `pdf_render::Interrupt`. A printed page is
`(dpi / 72)²` times the pixels of a 72 dpi page, once for every page in the range. ADR 0668 moved
the screen's drawing off that thread because a page written to draw for 27.6 s took the window with
it: no repaint, no key read, and no thread from which an interrupt could be raised. Printing still
had that shape.

**Decision.** `viewer_host::printing` draws a sheet: `SheetDrawing` draws a display list onto a
target on a thread of its own, under an interrupt the rasteriser reads once per command.
`stop` raises it, `wait_within` waits a bounded time, and dropping it stops it too.
`PrintingPage` is the part both windows shared: the core's `PrintPage` answer, its draw, and at
the end the reports, `faults_after_drawing` (ADR 3122) and the "page N did not print" sentence.
The pixels still go into the print context as each toolkit does it.

- **Qt.** The bridge's `print_page` becomes `print_page_start`, `print_page_wait(millis)` (empty
  while the page is drawing) and `print_stop`. `runThePrintDialogue`'s loop turns the window's loop
  between 20 ms waits. It shows a window-modal `QProgressDialog` (page n of m, put up after 400 ms)
  whose Cancel or Escape calls `print_stop`, and it holds `busy_` so no key or timer reaches the
  host mid-job. A stopped job calls `QPrinter::abort`. Its last word is "printing was stopped at
  page N".
- **GTK.** `draw-page` starts the sheet and calls `gtk_print_operation_set_defer_drawing`. A 20 ms
  timeout paints the raster and calls `draw_page_finish` once the sheet is drawn. The status line
  says which page of how many is drawing. While a page draws, Escape stops it and every other key
  is refused out loud. A stopped page cancels the operation before it finishes the page.

**Why GTK's own progress dialogue is not the cancel.** `gtk_print_operation_cancel` only sets a
flag. GTK 4.18's `print_pages_idle` reads it only while no page is deferred
(`GTK_PAGE_DRAWING_STATE_READY`), and a host cannot see the flag. So that dialogue's Cancel could
not reach the interrupt. The window's Escape can.

**Evidence.** `printing::sheet_drawing::tests::a_sheet_past_its_budget_is_stopped_from_the_toolkits_thread`:
a page measured to draw for more than 200 ms at 300 dpi starts in under 50 ms. Stopped 50 ms in, it
reports `Drawn::Stopped` within 100 ms of the stop. `a_print_job_stopped_by_the_reader_says_where_it_stopped`
drives the Qt host's start, stop, wait and finish.

**Cost.** One thread per printed page, and a poll on the toolkit's loop while a page draws. The
window is held busy for the job's length, which is the length it was frozen for before.
