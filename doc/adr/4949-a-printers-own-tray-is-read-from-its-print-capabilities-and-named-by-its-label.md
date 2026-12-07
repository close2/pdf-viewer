# 4949 — A printer's own tray is read from its PrintCapabilities and named by its label; a tray it does not offer is refused

Session 2593. Status: **accepted**. RFC 0017 section 4.2; ADRs 4870, 4903; ISO 32000-2 §12.2 Table 147.

## Context

RFC 0017 section 4.2 lists `--tray NAME/auto`. ADR 4870 built the five input bins the Print Schema's
`JobInputBin` keyword page names for every printer (`psk:AutoSelect`, `psk:Manual`, `psk:Cassette`,
`psk:Tractor`, `psk:AutoSheetFeeder`) and left a printer's own bins ("Tray 2") to the round that reads
the queue's `PrintCapabilities`. No clause of ISO 32000-2 names a tray: Table 147's
`/PickTrayByPDFSize` chooses by size, which is `auto`. The names are the printer's, and Windows states
them in the queue's capabilities document (Microsoft's Print Schema, learn.microsoft.com
`printdocs/printschema`): each choice is a `psf:Option` of a `psf:Feature`, both named by qualified
names, the driver's own in a namespace it declares, with a `psk:DisplayName` property for people.
Three features hold the bin, `JobInputBin`, `DocumentInputBin` and `PageInputBin`, of which the
keyword pages say "Both should not be specified simultaneously"; the framework's "per page settings in
a Page Level ticket override the identical per page settings in a Document or Job Level ticket" makes
a page-scoped setting in the job's ticket every page's default.

## Decision

1. **Reading.** `print_job::capabilities::input_bins` reads every named option of the three features,
   resolving each qualified name by XML Namespaces' scoping, ordered job, document, page. An option
   without a `name` is selectable only by restating its scored properties, which no ticket this tree
   writes does, so it is not offered. `print_windows::input_bins` asks the print ticket provider
   (`PTOpenProvider`, `PTGetPrintCapabilities` with no ticket of the job's, so the queue's default
   ticket) in a multithreaded apartment of its own.
2. **Naming.** `--tray` takes the five words as before; any other word is a tray of the queue's own
   (`TrayAsked::Queue`), matched without regard to case against an option's display name, its local
   name, or its name as the document wrote it, from the first feature in that order that has one. Two
   options of one feature answering to the name is a refusal naming both.
3. **Stating.** The ticket states the bin under the feature that offers it, the option in its own
   namespace bound on the ticket's root to `qbin` (`psk` for the schema's own), so a consumer that
   resolves names against the root alone reads it as well.
4. **Never dropped.** A name the queue does not offer stops the job with status 2, naming every bin
   it offers, or saying it offers none. A queue whose capabilities cannot be read stops a job naming
   its own tray with status 7. One of the five sent to a queue is checked the same way where the
   capabilities read, and stated as the queue offers it; where they do not read, it is stated as
   before and the report says so. `auto` is never looked up: `AutoSelect` is what a printer does
   where no bin is stated, so a queue offering no bin by that name loses nothing.
5. **Dry run.** `--dry-run` looks a queue's own tray up in the queue `--printer` names, or the
   default — the queue the package is meant for — and the report's `tray:` line states the label,
   the option and the feature. A keyword under `--dry-run` reads nothing, as before.
6. **`--choose`** refuses a queue's own tray with status 2: the dialog's `DEVMODE` is the ticket there
   (ADR 4541), and the dialog's own paper source is where a person picks one.

## Consequences

`Tray` gains `Offered(InputBin)`, so `Tray` and `Ticket` are no longer `Copy`. The C ABI's
`quorra_print_job_set_tray` keeps the five words (its C program refuses `drawer`); a queue's own tray
through it is left. Tests: `capabilities.rs` on a sample written from the framework page,
`ticket.rs`'s namespace test, `steps.rs`' three `offered_tray` tests, `quorra_print.rs`' off-Windows
status 7, and the Windows CI loop's refusal to "Microsoft Print To PDF", which prints the bins it
offers.
