# 5054 — The GDI raster transport sends strips counted against the budget before anything

Session 2606. Status: **accepted**. RFC 0017 sections 2.3, 3.1, 3.8, 4.1 and 4.4; A1762 item 1;
ADRs 4525, 4543, 4709, 4870, 4974, 4999, 5053.

## Context

Section 3.8's table: "`--raster --route gdi`, a v3 queue with `CHECKPNGFORMAT` true — `StretchDIBits`
with `BI_PNG` bands"; "a v3 queue without PNG — uncompressed bands, white skipped, grey at 8 bits,
**checked against `--max-spool` before anything is sent**". Section 2.1 is why: GDI spools a bitmap
uncompressed (KB 919543), and the owner's aborted jobs are the product (A1762 item 1, "regularly
abort"). Microsoft's `StretchDIBits` page: "applications must call the CHECKJPEGFORMAT or
CHECKPNGFORMAT escape to verify that the printer recognizes the JPEG or PNG image"
(<https://learn.microsoft.com/en-us/windows/win32/api/wingdi/nf-wingdi-stretchdibits>).

## Decision

1. **Two kinds of band.** A sheet is *drawn* in ADR 4999's bands — windows of the sheet's own
   device grid, `MAX_PIXELS / width` rows, aligned down to whole strips — and *cut* into strips of
   64 rows, section 2.3's *GDI bands* grain. A strip is one `StretchDIBits`. A page on an n-up
   sheet is drawn in its cell's window under the XPS writer's placement (ADR 4869).
2. **Encoding.** A strip of white alone is not sent. With PNG, each strip is an RGB PNG
   (`BI_PNG`, `biBitCount` 0). Without, a strip whose pixels are all grey is 8 bits over the 256
   greys' palette, any other 24-bit BGR (`BI_RGB`), rows bottom-up and padded to four bytes.
3. **Whether PNG.** `print_job::gdi::png_sample` — one white pixel through the strips' own encoder —
   is put to the queue's driver (`QUERYESCSUPPORT`, then `CHECKPNGFORMAT`) when the job is
   prepared, so the budget is counted on the encoding that will go. A dry run, or a queue that
   cannot be asked, goes uncompressed: the worst case, said. Before `StartDoc`, every PNG strip is
   put to `CHECKPNGFORMAT` again, and one the driver refuses stops the job with nothing sent.
4. **The budget is a count.** Each strip's spool is its `EMR_STRETCHDIBITS` record, [MS-EMF]
   section 2.3.1.7: 80 bytes of fields, the 40-byte header, the colour table and the bits padded to
   four. The writer stops the moment the sum passes `--max-spool` (status 6, the figure counted, the
   sheet it was reached on, and what would fit), so a refused job holds at most the budget in
   memory, and nothing reaches the spooler.
5. **One artefact.** The strips are a band stream (`print_job::gdi::write`, a container this tree
   states: magic, resolution, sheet records, strip records each with its `BITMAPINFOHEADER`). It is
   what `--dry-run` writes, what `gdi::read` reads back on any system, and what `print-windows`'
   `abi::gdi` hands to GDI strip by strip — pixels and settings only, as section 4.4 requires.
6. **On paper.** A device context made from the job's ticket converted by the driver at job scope
   and validated (ADR 4974's conversion), or the dialog's `DEVMODE`. Each strip is placed by
   `strip_destination`: its rows scaled from the job's resolution to `LOGPIXELSX/Y`, less
   `PHYSICALOFFSETX/Y`, each strip ending on the device row the next begins. A sheet with its own
   paper (`--paper=auto`, ADR 4870) resets the context to it (`ResetDCW`) before its page. A failed
   page aborts the document (`AbortDoc`).
7. **`--wait`** follows the job by the number `StartDoc` returned, through ADR 4543's `GetJob`
   observation alone, as no status event reports on a GDI job.

## Consequences

`print-job`'s `gdi_bands.rs` holds the stream to the oracle's page pixel for pixel, uncompressed and
PNG, banded and whole, a cell on a sheet, a blank sheet, the record sizes, and the budget at,
below and far below the count; `print-windows` tests the destination arithmetic and the
executable's dry run. The `abi` gains eight `unsafe fn`s and two blocks (`unsafe_position`). CI
prints two fixtures through GDI to "Microsoft Print To PDF" and reads them back with `printed_check
--raster`; its report says whether the runner's driver answered `CHECKPNGFORMAT` and whether it
takes XPS. Not measured here: a real v3 queue (A1762 item 2).
