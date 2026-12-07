# 4829 — The C ABI's window holds its print before the record, and the level is a row of the restrictions menu

Session 2578. Status: **accepted**. ADRs 4797, 4337 (point 5), 3991, 1291, 1145; record 2574;
`CLAUDE.md`'s rule *A document's restrictions are the reader's to set*.

## Context

ADR 4797 held the GTK, Qt and C ABI session print routes on their named losses before the first
page, through `viewer_host::printing::hold`. It left two things. The C ABI's window
(`quorra_window_*`) owed its `PRINT` record as soon as the core granted the print, and the caller
then printed what the screen showed, so a page missing a mark could still print with no word. And
the level sat on `WindowState::print_losses`, set only by `--print-losses=`: the restrictions menu,
where `CLAUDE.md` asks for the four levels and their controls in one place a host supplies, did not
offer it.

## Decision

1. **The level is an act of the machine's, in `viewer_host::Restrictions`.** `Act::PrintingWithLosses`
   and `ActLevel::PrintLosses` join the acts ADR 3991 gave four levels to: `Restrictions` holds the
   level beside the others, `standing` sets it from `Settings::print_losses`, and
   `WindowState::print_losses` is gone, so there is one place it is read. Every host's menu is
   built from `Restrictions::rows`, so the row appears in GTK's menu button, Qt's menu bar, the
   C ABI window's `quorra_window_restriction_*` and `viewer-ui`'s card with no host-local list.
   GTK needed one line, the action's name `printlosses`. The level is kept where the other acts
   are kept: in the window's `Restrictions`, for the window's life, starting from the command line.
   No act is saved between launches, and this one is not either.
2. **The C ABI's window holds the grant before the record.** `Window::print` asks `hold` over every
   page of the document, at `restrictions.print_losses()`, before it owes `PRINT`. Every page is
   counted because the caller's own dialogue chooses the pages after the record, so the choice is
   not known yet. This is GTK's rule where its dialogue chose no range.
   - `print` owes the record. `warn` says the losses first and then owes it.
   - `refuse` says the sentence that names every loss and ends the print as
     `quorra_window_print_finish` would. §8.11.4.5's groups revert, and an arrival that waited opens.
   - `ask` owes one `QUORRA_OWED_QUESTION`, headed "Marks this print would leave out", and keeps the
     grant. `quorra_window_answer` answers it: yes owes the record, no says the declined sentence and
     ends the print. `question_waiting` counts the question, so the shared half puts up no other
     question while it is out. A print ended before the answer drops it.
   No route-local decision is added: the window calls the same `hold` the toolkits call.
3. **A C caller sets the level by number.** `QUORRA_POLICY_PRINT_LOSSES` (10) is a
   `quorra_settings_set` policy, in the header and the C# constants. The default is `ask`, as ADR
   4797 set it.

## Consequences

- A C window's print of a page with nothing to lose is unchanged: the record is owed at once.
- Each page is interpreted once more before the record, as on the other routes (ADR 4797's
  consequence). The count runs on the caller's thread inside the call that granted the print.
- `viewer-ui`'s window previews a print and sends no paper, so the level it shows changes nothing
  there yet. The row is shared because the menu is one list, and a print route added to that
  window reads the level from the same place.
- No entry point was added, so the ABI's entry-point counts stand.
