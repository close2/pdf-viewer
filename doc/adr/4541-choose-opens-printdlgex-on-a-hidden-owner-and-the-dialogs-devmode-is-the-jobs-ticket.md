# 4541 — `--choose` opens `PrintDlgEx` on a hidden owner, and the dialog's whole `DEVMODE` is the job's ticket

Session 2537. Status: **accepted**. Builds RFC 0017 §4.3's "printer selection first"; amends ADR 4526
point 3 for a `--choose` job.

## Decision

1. **Order.** The document is opened and counted first (a file that does not open is status 3
   whatever the queues hold); then the queue, named or the default, and its `DEVMODE`; then the
   dialog; then the pages the dialog chose are interpreted, written, read back and checked, and the
   losses decided (ADR 4512) in `Mode::Dialog`. RFC 0017 §4.3 says "losses found before the dialog";
   the losses depend on the pages, and the dialog chooses the pages, so they are found after its
   answer and before anything is spooled. A loss on a page the reader deselected is not a loss of
   the job.
2. **The call sequence** (`src/abi/dialog.rs`), on a thread of its own in a single-threaded
   apartment, so the spooling thread's multithreaded apartment is untouched: the window station
   must be visible (`GetUserObjectInformationW`, `UOI_FLAGS`, `WSF_VISIBLE`), else the dialog
   refuses — a service's dialog waits for an answer nobody can give; `OpenPrinterW`; the queue's
   `DEVMODE` (`DocumentPropertiesW`, `DM_OUT_BUFFER`) with the seed written over it and validated by
   the driver (`DM_IN_BUFFER | DM_OUT_BUFFER` over the same buffer); `GetPrinterW` level 2 for the
   driver and port; both in movable global blocks (`DEVNAMES` laid out by `dialog::devnames`);
   `CreateWindowExW` of class `STATIC`, never shown, as the owner `PRINTDLGEXW` requires;
   `PrintDlgExW` with `PD_USEDEVMODECOPIESANDCOLLATE | PD_NOSELECTION | PD_NOCURRENTPAGE |
   PD_HIDEPRINTTOFILE` (and `PD_PAGENUMS` where ranges are offered), `nMinPage` 1, `nMaxPage` the
   page count, up to 64 ranges, `START_PAGE_GENERAL`; `DestroyWindow`; `GlobalFree` of the blocks
   the structure holds afterwards.
3. **The seed** is RFC 0017 §4.3's order — options, else Table 147 (`/PrintPageRange`, `/Duplex`,
   and `/NumCopies`, since this is the dialogue §12.2 names) — and each offered value is a report
   line with its source.
4. **The answer wins.** `PD_RESULT_PRINT` is a choice; `PD_RESULT_CANCEL` and `PD_RESULT_APPLY`
   (Apply, then Cancel) print nothing and exit **8**. The printer is `DEVNAMES`' device; the pages
   are the ranges where `PD_PAGENUMS` is set, else every page; the report states copies, collate,
   duplex and paper from the returned `DEVMODE`'s `dmFields` (`devmode::Devmode::settings`, pure and
   tested on Linux), each "(the dialog)".
5. **The ticket is the whole `DEVMODE`**, converted at job scope by `PTOpenProvider` and
   `PTConvertDevModeToPrintTicket` (`JobTicket::Devmode`), not the four settings mapped back into
   this tree's markup: a tray, a colour mode or a quality the reader chose on the driver's own page
   is in the driver's private part, and a mapping would print without it — a silent wrong
   print. The package's own ticket carries the mapped settings and is not passed to the writer.

## Consequences

Nothing here has run: CI cannot click a dialog, and the owner's machine is where a reader's choice
is confirmed to reach the printed page (copies, duplex, a tray, a range). CI checks that it builds and
lints for both Windows targets; its `print-windows` job must stop expecting status 9 from `--choose`
(the step would now open a dialog on the runner).
