# 4797 — A dialogue's print counts its losses after the dialogue and asks before the first page

Session 2574. Status: **accepted**. ADRs 4337 (points 4 and 5), 4512, 4127; RFC 0017 §§0, 4.3;
record 2573; `CLAUDE.md`'s rule *A document's restrictions are the reader's to set*.

## Context

ADR 4337 point 5: "A print route counts the named losses before the first sheet is spooled", and the
reader's four levels decide — `off` prints and logs, `warn` prints and says so, `ask` asks in the
dialogue mode, `on` refuses. The windowless Windows printer did this through
`print_job::job::decide` (ADR 4512). The three dialogue routes did not: the GTK window, the Qt window
and the C ABI's `quorra_print_page` said each page's losses as that page was drawn — after earlier
pages were already in the print system's hands — and never asked. Record 2573 found it. The owner's
words on printing are why it matters: an older pdfium "just omitted text of input fields. something
like this should never happen".

## Decision

1. **One decision for every route.** `viewer_host::printing::hold(viewer, pages, level)` counts the
   losses on the job's pages and hands them to `print_job::job::decide` in `Mode::Dialog` — the same
   function the windowless printer calls. No route has a copy of either half. `viewer-host` depends
   on `print-job` for it. The losses are `viewer_core::PrintPage::losses`, asked of the same
   `Query::PrintPage` the page is then drawn from, so every loss names its page and object number
   (ADR 4337 point 4).
2. **Where the count happens.** After the print dialogue, when the pages are known, and before the
   first page is drawn:
   - **GTK**: in `begin-print`, over the dialogue's ranges, or over every page where it chose the
     current page or a selection, so a loss is never missed. GTK spools nothing until `draw-page`
     has run, so a job cancelled there leaves nothing in a queue.
   - **Qt**: once `QPrintDialog` is accepted and the paper stated, over the chosen pages, before
     `QPainter::begin` opens the printer.
   - **C ABI**: `quorra_print_hold`, which a host calls after its own dialogue and before its first
     `quorra_print_page`.
3. **Where the level is read.** It is the reader's and a host supplies it, never `pdf-model`:
   `viewer_host::printing::PrintLosses` at `--print-losses=refuse|ask|warn|print`, carried in
   `viewer_host::Settings` (and `Policy::PrintLosses`) onto `WindowState::print_losses`. The C ABI's
   session has no settings, so its caller passes a `QUORRA_LEVEL_*` with each `quorra_print_hold`.
   The words run in `--links=`'s direction, because the permissive end is the one where the job is
   printed. **The default is `ask`**, which is what `decide` does for a dialogue whose reader stated no
   level, and ADR 4337's: a window has a person to ask.
4. **What `ask` shows.** One question, titled "Marks this print would leave out". It names every loss
   with its page and object number, says that nothing has been sent, and offers the "Go ahead" and
   "Do not" every question here offers. Closing it unanswered is "Do not". GTK puts it in the host's
   own question window and waits in a loop of its own inside `begin-print`: GTK draws the first page
   as soon as that handler returns. Qt puts a modal `QDialog` with "Do not" as its default. The C ABI
   hands the words out by `quorra_print_held`.
5. **What the others show.** `warn` says the losses once before the first page. `refuse`, and an
   `ask` declined, spool nothing, and the job's last word names every loss in place of "printing
   cancelled". `print` says nothing extra; each page's reports still say its losses as it draws, and
   that is ADR 4337's "logs".

## Consequences

- **Each page is interpreted twice**: once to count it and once to draw it. No raster is made for the
  count, and a page's interpretation is the cheap half of a page at a printer's resolution. Keeping a
  whole job's display lists to save the second interpretation would hold every page's marks in
  memory at once. A page whose sheet changes between the two, under `/PickTrayByPDFSize`, changes
  where a watermark sits and not whether an annotation draws, so the count stays true.
- The count runs on the window's thread, as `Query::PrintPage` already did for each page. A job of
  many pages makes the window wait while it is counted. Moving the count to a thread of its own is
  left for a measurement to justify.
- The four levels are a setting and a command-line word. They are not yet a row in the restrictions
  menu, and none is needed for the decision: a menu row sets `WindowState::print_losses`.
- The C ABI's window API (`quorra_window_*`) prints what its screen shows rather than
  `Query::PrintPage`'s pages, and is not held here. Its host counts nothing until it pulls printed
  pages.
