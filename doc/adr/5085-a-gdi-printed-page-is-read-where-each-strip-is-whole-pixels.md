# 5085 — A GDI-printed page is read where each strip is whole pixels

Status: **accepted and built** (`print-windows/examples/printed_check.rs`'s `--strips`). ISO 32000-2
§10.7.4; ADRs 4428, 4528, 5054.

## Context

CI run 48080935706 (`main` at `bb83d0d62`) failed check 3 for `soft-masks.pdf` sent `--raster
--route gdi`: structural similarity 0.768 against `SIMILAR`'s 0.9, mean error 1.54, maximum 77.
The printed PDF in that run's artifact answers where the difference lives:

- The driver re-encoded every strip as `DCTDecode` (`pdfimages -list`: 104 placements of 11 JPEG
  images, 5100 by 64 at 600 dpi) although the job sent `BI_PNG`. That costs little: `mutool`'s
  drawing of the printed page against ours of the original is 0.99942, and every flat colour is one
  or two levels off.
- The content stream places each strip edge to edge, each under a clip of its own rectangle, 7.68
  points tall. At 72 dpi a boundary falls 0.68 into a pixel row. This tree draws an image's edge at
  its coverage — §10.7.4's departure (1), recorded on that row — so a boundary pixel is covered
  0.68 by one strip and 0.32 by the next, composited one over the other, and the page shows
  through: a light row every 7.68 pixels (row 92: 216, 102, 107 where both pages are 210, 79, 84).
  On flat colour those rows are all the structure there is, and the similarity falls to 0.768. The
  vector page passed at 0.977 only because 71 of its strips are white and left out.
- §10.7.4's own image rule ("only those pixels whose centres lie within the region shall be
  painted") paints each boundary pixel from exactly one strip, which is why `mutool` shows no seam.

So the failure was the reading's, not the print's or the transport's. Our departure (1) on edges
that meet is ours to change, but in the renderer and against what the ledger's §10.7.4 row prices,
and not in a print check.

## Decision

`printed_check --strips DPI` is `--raster` for a GDI job at the job's resolution, which CI reads
from the report's `resolution:` line. It compares both pages at the coarsest resolution at or
above 72 dpi at which a strip of `STRIP_ROWS` rows at `DPI` is a whole number of pixels: `n`
pixels a strip, `n` the least whole number not below `72 * STRIP_ROWS / DPI`, so `DPI * n /
STRIP_ROWS` dpi: 75 dpi at 600 (8 pixels a strip) and at 300 (16), 72.656 dpi at 150 (31). Strips start at the sheet's top row, so every boundary is a pixel boundary and
neither departure (1) nor the clause's rule has a pixel to split. The size and its arithmetic are
integers. The bound stays `SIMILAR`; nothing is widened.

The read: soft-masks 0.99918 and vector-page 0.99970 at 75 dpi on run 48080935706's own files,
and 1.00015 at 150 dpi, so the driver's JPEG is not a question for the owner and Q2108 is not
written.

## Consequences

The XPS `--raster` route (ADR 4999's bands) keeps 72 dpi: its band height is a budget's quotient,
not a constant, and it is not on CI. The seam is still what this tree's reader draws of any PDF
whose images meet inside a pixel; that is departure (1)'s cost, now with a witness:
`soft-masks.gdi.printed.pdf` in the artifact of run 48080935706.
