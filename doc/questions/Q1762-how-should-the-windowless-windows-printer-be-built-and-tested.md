# Q1762 — How should the windowless Windows printer be built and tested?

Source: the owner's request of 2026-12-03 for a library and an executable that print PDFs on Windows
without a window, its two additions the same day, and RFC 0017 (round 2504).
Status: **open** — answered when `A1762-how-should-the-windowless-windows-printer-be-built-and-tested.md` exists beside this file.

## Why it needs the owner

RFC 0017 proposes the design. It also fixes what is printed, in ADRs 4337 to 4340. Six choices in it
are the owner's: a default, a machine, a scope, a licence, one reading of a malformed file, and a
sample. Phase 1 (checks and fixtures, on Linux) can start whichever way these are answered.

## The questions, each with a recommendation

1. **The route and its budget.** RFC 0017 §3.8 always sends this program's own raster, at the
   printer's resolution clamped to 150–600 dpi. The transport is chosen by queue:
   - an XPS package of PNG bands where the driver is XPS-based;
   - `StretchDIBits` with PNG bands where a GDI driver takes PNG;
   - otherwise the XPS package or uncompressed bands.

   A job whose predicted spool passes `--max-spool` is not started. It is reported instead, with
   the resolution at which it would fit.

   *Recommendation*: this order, and 512 MB. For scale, the 46-page sample is 21 MB as PNG bands
   and 1.2 GB as the uncompressed bitmaps Ghostscript's `mswinpr2` spools.
2. **A Windows machine with real printers.** CI's `windows-latest` can print to "Microsoft Print
   to PDF" and read the result back, which checks the bytes with no printer at all. That does not
   answer the one unknown that decides the default: whether a v3 (GDI) driver keeps an XPS
   package's PNG pages compressed, or expands them into an uncompressed spool.

   *Recommendation*: one machine reachable from rounds, with a v3 PCL or PostScript driver, a v4
   driver and a printer on the Microsoft IPP Class Driver.

   Options:
   - a machine and printers;
   - CI only, with the v3 question answered by a person running one command;
   - neither, and phase 2 ships the uncompressed fallback under the budget.
3. **CUPS work.** CUPS 3 drops filters, and IPP Everywhere renders on the client, so the market for
   a CUPS filter is shrinking. Phase 1 writes PWG Raster anyway, so a `pdftoraster`-style filter
   would be a small by-product.

   *Recommendation*: no CUPS work now. Ask again after phase 1.

   Options:
   - no;
   - a CUPS 2 filter after phase 1;
   - a PAPPL printer application after phase 1.
4. **The executable's licence and distribution.** *Recommendation*: Apache-2.0, as the rest of the
   project (the owner's answer of 2026-09-03), shipped as its own `quorra-print.exe` in the release
   beside `quorra.exe`.

   Options:
   - as recommended;
   - inside the main download only;
   - another licence.
5. **A field whose stored appearance shows other text than its value** (ADR 4338 point 5). §12.5.5
   makes the appearance stream what is drawn, so the clause's reading is to print the appearance
   and name the mismatch in the job's report.

   *Recommendation*: that reading, which is ADR 4338 as written.

   Options:
   - print the appearance and name it;
   - print the value and name it (a repair, as for an appearance with no text);
   - refuse the job by default and let the reader's level decide.
6. **A sample that aborted.** The research found the mechanism reported many times, but no public
   PDF attached to a report of a gigabyte GDI spool. The sizes in RFC 0017 §2.3 reproduce that
   route by arithmetic. One of the documents whose jobs aborted on the owner's printers would
   confirm the figures against the real case.

   *Recommendation*: a document, if one can be shared. It would be kept under
   `~/scratch/print-samples/` and never committed.
