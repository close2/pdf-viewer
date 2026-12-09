# 5261 — The confined window prints through its worker, and both GTK windows run one dialogue

Session 2632. Status: **accepted, built**. It moves no ledger row: the clauses it reaches — §12.2's
Table 147, §7.6.4.2's Table 22 bits 3 and 12, §8.11.4.5, §12.5.6.22 — were read for the in-process
window (ADRs 1203, 2840, 2908, 2919, 4337, 4797), and the confined window now asks the same
functions through the pipe. Code: `crates/viewer-gtk/src/host/printing.rs` (`PrintingWindow`,
`Spooling`, `run_the_print_dialogue`), `crates/viewer-gtk/src/confined/printing.rs`,
`crates/viewer-gtk/src/confined/courier.rs`, `crates/viewer-host/src/printing/losses.rs`
(`hold_counted`), `crates/viewer-host/src/printing/sheet_drawing.rs` (`PrintingPage::crossed`),
`crates/viewer-core/src/query.rs` (`PrintPage::losses_of`). Context: ADR 5005 (GTK's thread never
waits on the pipe), ADR 5189 (answers asked with the next exchange), ADR 4127 (a printed page draws
off the toolkit's thread), `doc/todo/15` row 1.

## Context

GTK's print operation asks three things synchronously that only the viewer answers:
`request-page-setup` wants a page's `PrintSize`, `begin-print` wants the job held over every chosen
page's losses before it returns, and the dialogue opens on `Preferences`. In the confined window that
viewer is behind a pipe, and GTK's thread does not wait on it. Round 2630 read GTK 4.18.6's
`gtkprintoperation.c` and `gtkprintoperation-unix.c`. `gtk_print_operation_cancel` only sets a flag.
`print_pages_idle` reads that flag once a deferred page is finished, and `unix_end_run` returns before
`gtk_print_job_send` when the flag is set. So a job cancelled from a deferred first page spools nothing,
provided `draw_page_finish` follows the cancel. Without the finish, the operation waits forever.

## Decision

1. **The answers cross before they are asked for.** When a batch's events grant a job
   (`Event::Printing`), the courier asks `Preferences` and every page's `PrintSize` in the same
   exchange. The dialogue opens only once those answers arrive, and `request-page-setup` reads them on
   GTK's thread. Every page is asked, because the reader may check the tray box for a document that did
   not ask for it.
2. **The hold moves to the first `draw-page`, which defers.** `begin-print` holds nothing here. The
   first page defers its drawing, and the courier then asks `PrintPage` of every chosen page. As each
   answer crosses, the courier counts that page's losses (`PrintPage::losses_of`, the rule
   `PrintPage::losses` itself states) and drops the page's display list, so no list outlives its count.
   `viewer_host::printing::hold_counted` decides at the reader's `--print-losses=`, which is the same
   decision and the same wording every route uses.
3. **A refusal cancels, then finishes the deferred page.** *Ask* puts the in-process window's question,
   and the deferred page waits for the answer. A job that is let through asks each page's marks one at
   a time, draws them as `PrintingPage::crossed` off GTK's thread, paints them and finishes the page.
   Escape stops a page that is drawing rather than killing the worker. A worker that dies while a page
   waits refuses the job by the same cancel-then-finish order. Every input except Escape is held, and
   the hold is said.
4. **One dialogue.** The in-process window's `open_the_print_dialogue` becomes
   `run_the_print_dialogue` over a `PrintingWindow`, so both windows share Table 147's settings,
   §12.2's held scale, the paper chosen by page size, the refused file destination, the paper sent in
   `begin-print`, and the sentence the job ends on. The in-process side answers from its own viewer and
   holds the job in `begin-print`, as before. `Spooling` names the operation's defer, cancel, finish
   and paint, so a test can drive a job without a printer.

## Consequences

- **The tests drive the signals, not GTK's operation.** Under `Xvfb`, GTK found no printer to run one
  on (round 2630's `cancel.c`). `confined::tests::printing` makes Ctrl+P's grant, then calls what
  `begin-print` and `draw-page` call, on a sheet that records what was done to it. It claims this
  window's half: the sizes crossed with the grant, the hold is the worker's count, and a refused job is
  cancelled before its page is finished and paints nothing. That GTK then sends nothing rests on GTK's
  source, not on a test. A planted change that dropped the cancel failed the refusal test.
- What a type 1 shading's programs met while this side drew is not asked
  (`PrintingPage::crossed`), because that record stays with the worker's interpretation. The confined
  screen has the same limit, and `doc/todo/15` names it.
- The opening costs one `PrintSize` round trip per page, once per job, on the courier's thread.
