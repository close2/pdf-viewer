# 4528 — CI prints two fixtures to "Microsoft Print to PDF" and reads them back

Session 2534. Status: **accepted**. Builds ADR 4428 point 2, check 3's Windows half.

## Decision

1. **The job** `print-windows` on `windows-latest`: build `quorra-print` and the example
   `printed_check`; write the fixtures (`examples/print_fixtures.rs`, from
   `tests/support/fixtures.rs`, shared with the Linux tests); add a printer `Quorra print check`
   with the inbox `Microsoft Print To PDF` driver on a local port whose name is a file path, one per
   fixture — the port is the "output port set to a file", and it is why no "Save As" window opens;
   print each with `quorra-print --printer … --paper Letter`; wait up to two minutes for the file.
2. **The fixtures**: pdfium 932's shape (three text fields with values and appearances, nothing
   else on the page) and a vector page (text, a fill, a stroke, Table 147's `/NumCopies` and
   `/Duplex`). Both Letter-sized, so the printer's paper holds each at its own size.
3. **What `printed_check` asserts** of each printed PDF against the original, both read by this
   tree under the print intent: one page; a page size within one point of the original's; **every
   text field value the original printed is in the printed page's text** (§9.10's extraction, so
   it rests on ADR 4422's glyph runs carrying their Unicode); **no image on the printed page**, as
   neither package had an image or a fallback region; and structural similarity at 72 dpi at least
   0.9 overall — a bound stated here and chosen as evidence, not derived, since the consumer is
   Windows' XPS rasteriser and the PDF driver (ADR 4428's consequences: a failure the read-back half
   passes is a question about the consumer).

4. **The check was calibrated here** (trap 13): the form against itself passes with similarity
   1.0; the form against a blank Letter page fails, by its three field values — and reads overall
   similarity 0.993, so the similarity bound alone would not see pdfium 932's defect. The text
   check is the one that does, and it is the one that may not be loosened.

## Consequences

The first run of `print-windows`' `abi` and of the whole Windows half is CI's. A failure there is
read against ECMA-388 and Microsoft's documentation before anything in the writer moves.
