# 4526 — A silent job loads the package into the XPS object model and adds its pages to a print job's writer

Session 2534. Status: **accepted**. Builds RFC 0017 §3.3 and §4.3's silent mode; ADR 4512 decides
its losses.

## Decision

1. **Every check comes before the first Windows call.** The executable reads the document under
   the print intent (ADR 4339), collects ADR 4512's losses, writes the package, reads it back and
   looks for each text field's printed characters among that page's glyph runs (ADR 4481's check,
   now on every job, not only in the read-back instrument). A field the package lost is a loss like
   any other. `print_job::job::decide` runs once, in `Mode::Silent`, so the job never asks: no
   level stated, or `ask`, refuses with status 5, and `on` with status 4.
2. **The printer**: `--printer NAME` must be among `EnumPrinters`' level-4 names (local and
   connections), else status 7 naming it; with none named, `GetDefaultPrinter`, and with no default
   status 7. The report states the queue's `DEVMODE` (`DocumentProperties`: `dmCopies`, `dmDuplex`,
   `dmPaperSize` where `dmFields` sets them) and whether `GetPrinterDriver` level 8 sets
   `PRINTER_DRIVER_XPS` — ADR 4428 point 2's "which path it exercised".
3. **Settings**, RFC 0017 §4.3's order: `--copies`, `--duplex`, `--paper` first; else Table 147's
   `/NumCopies` (a count below one states none) and `/Duplex`; else nothing is written and the
   queue's defaults hold, since a job's ticket is a delta over them (`print_windows::settings`).
   Copies map to `psk:JobCopiesAllDocuments`, duplex to `psk:JobDuplexAllDocumentsContiguously`'s
   `OneSided` / `TwoSidedLongEdge` / `TwoSidedShortEdge`, paper to `psk:PageMediaSize`'s `ISOA3`,
   `ISOA4`, `ISOA5`, `NorthAmericaLetter`, `NorthAmericaLegal`, `NorthAmericaTabloid`. `--pages`,
   else Table 147's `/PrintPageRange`, selects which pages the package holds. The same ticket is
   in the package and is the job's `jobPrintTicketStream`.
4. **The call sequence** (`src/abi.rs`): `CoInitializeEx` (multithreaded);
   `CoCreateInstance(XpsOMObjectFactory)` as `IXpsOMObjectFactory1`; `CreatePackageFromStream1` over
   a `CreateStreamOnHGlobal` stream holding the package; `CoCreateInstance(PrintDocumentPackageTargetFactory)`;
   `CreateDocumentPackageTargetForPrintJob(printer, job name, no output stream, ticket stream)`;
   `GetPackageTargetTypes` — OpenXPS where offered, since `print-job` writes ECMA-388, else MS XPS;
   `GetPackageTarget` as `IXpsDocumentPackageTarget`; `GetXpsOMPackageWriter` with the sequence's
   part name; then for each document `StartNewDocument` and for each page reference `GetPage` and
   `AddPage` at the page's own dimensions; `Close`; `CoUninitialize`.
5. **"Spooled" is the writer closed.** Whether the job then printed is `--wait`'s, phase 3.

## Consequences

Nothing here ran on Windows in this round; CI's job (ADR 4528) is its first run. That the spooler
merges a job's ticket over the queue's defaults is Microsoft's documentation read, and a real
queue's confirmation is the owner's machine's.
