# 4428 — The XPS writer is checked twice: read back here, and printed to PDF on Windows

Session 2519. Status: **accepted**. It extends ADR 4340's check 3 to the XPS route and sets RFC
0017's phases after `doc/questions/A1762`.

## Context

ADR 4340 check 3 compared a route's decoded bytes with the oracle. An XPS page is not pixels: a
consumer rasterises it. Two things can then go wrong: the writer can write something other than the
list (ours to prove, on any machine), and a consumer can draw our markup differently (evidence
only, on Windows). A1762 item 2: "print-to-pdf should be a suitable printer"; item 3: no CUPS
work; item 4: Apache-2.0, shipped beside `quorra.exe`.

## Decision

1. **The read-back half, on Linux, every round that touches the writer.** `print-job`'s
   `xps::read` parses the package it wrote back into a display list. `render-cpu` draws it and the
   original list at the same resolution. Every exact row of RFC 0017 §3.5 must be byte-equal; every
   constructed row is held to the bound its ADR states (1/255 per channel for ramps and meshes,
   anti-aliased edges only for transfer functions); fallback regions are byte-equal by construction.
   Check 1 is run on the read-back list as well, so a field value lost by the writer fails here.
2. **The Windows half, in CI on `windows-latest`.** `quorra-print` prints ADR 4340's fixtures and
   section 2.2's samples to "Microsoft Print to PDF" through the Print Document Package API, with
   the output port set to a file. The resulting PDF is read by this tree and must show:
   - every field value in the page's text, found by check 1 on the output, which needs ADR 4422's
     glyph runs;
   - images only where the package had an image or a fallback region, so nothing was rasterised
     that the report did not name;
   - pixels within `raster-compare`'s tolerance of the oracle's, stated beside the test.
   The job records whether `GetPrinterDriver` reports the queue XPS-based, so the run says which
   path it exercised. It says nothing about XGC; a v3 queue is the owner's machine's (RFC 0017 §3.3).
3. **Phases**: phase 1 as built; phase 2 the `print-job` crate and its writer, then `print-windows`'
   silent mode and the CI job; phase 3 the dialog, `--wait`, the GDI raster transport and the C ABI;
   phase 4 confinement; phase 5 constructions the phase 2 census earns. No CUPS phase.
4. **`quorra-print.exe` is Apache-2.0** and ships as its own file in the release beside
   `quorra.exe`.

## Consequences

A real printer's output is still never an expected value. A failure of the Windows half that the
read-back half passes is a question about the consumer, recorded with its page, and settled
against ECMA-388's text, as a disagreement with another PDF renderer is settled against ISO 32000-2.
