# 4974 — Under `--choose` the tray asked for is the driver's conversion of a ticket into the dialog's `DEVMODE`

Session 2596. Status: **accepted**. RFC 0017 sections 4.2 and 4.3; ADRs 4541, 4870, 4949.

## Context

Under `--choose` the dialog's `DEVMODE` is the job's ticket (ADR 4541), and `--tray` reached only the
package's own job ticket — a queue's own tray was refused outright (ADR 4949 point 6). Microsoft's
`DEVMODEW` page (learn.microsoft.com, `api/wingdi/ns-wingdi-devmodew`) says `dmDefaultSource`
"specifies the printer's default input bin. This must be one of the DMBIN-prefixed constants defined
in wingdi.h", with `DC_BINS` naming a printer's own numbers; the Print Schema's `JobInputBin` page
states its options and no `DMBIN_` number for any of them, and `psk:AutoSheetFeeder` has no
`DMBIN_` constant at all. A table from the five words to `DMBIN_` numbers would be this tree's
invention, and a queue's own tray has only the driver's number.

`PTConvertPrintTicketToDevMode` (`api/prntvpt/nf-prntvpt-ptconvertprinttickettodevmode`) converts a
ticket into a `DEVMODE`, "the user's default DEVMODE or the print queue's default DEVMODE ... used to
provide values ... when pPrintTicket does not specify every possible setting", and says to "use
DocumentProperties to correct the returned DEVMODE", which the dialog's seed already does.

## Decision

1. **The tray is carried in, not refused.** `--tray` under `--choose` is looked up in the queue the
   dialog opens on as a silent job's is (`offered_tray`): a queue's own by its label, one of the five
   as the queue offers it, `auto` read from nowhere; a name the queue does not offer stops the job
   with status 2 before the dialog opens, and unreadable capabilities stop a queue's own with 7.
2. **The driver makes the `DEVMODE`.** `dialog::tray_ticket` writes a ticket stating that bin and
   nothing else; `PTConvertPrintTicketToDevMode` at job scope over the user's default `DEVMODE` —
   the one the dialog opens on where no tray is asked — gives the `DEVMODE`; the job's other seeds
   are written over it and `DocumentPropertiesW` validates it, as before. The bin number is the
   driver's.
3. **The reader has the last word.** The dialog shows the bin under its own paper source, and the
   bin the reader leaves there is the one printed, so the package's job ticket states no tray under
   `--choose` (the report's `tray:` line says `the dialog`); a package bin could otherwise contradict
   the reader's choice.

## Consequences

The cost: a driver whose conversion drops a bin opens the dialog on its own default, which the
reader sees before pressing Print; nothing is sent that the reader did not see. The dialog thread
already holds a single-threaded apartment, which the provider calls accept. `print-windows`' unsafe
function count rises by one (`ticket_devmode`). Tests: `steps.rs`'
`under_choose_the_tray_named_is_the_one_the_dialog_opens_on` (the lookup, the ticket's single
feature, both refusals); the dialog itself needs a person and is not run in CI.
