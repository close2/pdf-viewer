# 5055 — On a v3 queue, the package and what XGC may flatten are held to the budget

Session 2606. Status: **accepted**. RFC 0017 sections 3.3, 3.5 and 3.8; A1762 items 1 and 2; ADRs
4428, 4709, 5054.

## Context

Section 3.3: on a v3 GDI queue the spooler converts the package with XGC, which "tries to
algebraically remove transparency (that is, alpha channel in colors and images and opacity and
opacity mask on Canvas) in WPF graphics as much as possible"
(<https://learn.microsoft.com/en-us/windows-hardware/drivers/print/high-fidelity-print-output>);
where it cannot, the region becomes a bitmap, spooled uncompressed. Section 3.5 asks that "the
report states that area and its uncompressed size on every v3 job, and the job is refused when it
passes `--max-spool`". Microsoft states no rule for which regions XGC can remove.

## Decision

1. **A v3 queue** is one whose `GetPrinterDriver` level 8 does not set `PRINTER_DRIVER_XPS`
   (`QueueDefaults::xps_driver == Some(false)`); XGC renders at its `DEVMODE`'s resolution, the
   larger of the two, else 300. A queue not read, or chosen in the dialog in place of the one read,
   is taken to keep the package.
2. **The prediction is section 3.5's v3 column, worst case**, over the package read back
   (`xps::read`), so it is of what the queue is given (`print_job::xgc`): an image is its own
   samples at 24 bits; an element, image or canvas with opacity under one, or with an opacity mask,
   is its device area at XGC's resolution and its contents are inside it; a gradient brush is its
   area; a list construct with no row is counted as its area. A bitmap is rows of `3w` bytes padded
   to four. Everything else is GDI vector at the package's size.
3. **Said on every v3 job**: each kind of construct's pixels and bytes, and the predicted spool —
   the package plus those bitmaps — named a prediction.
4. **Past `--max-spool`** the job is status 6 before anything is sent; the report names the
   costliest construct with its sheet and rectangle in points, and the alternative's size:
   `--raster --route gdi` drawn and counted under the same budget (ADR 5054), with whether its
   strips would be PNG — the one route on a v3 queue whose raster is not flattened again.

## Consequences

Tested on the prediction (`xgc_prediction.rs`: each row's cost, a doubled resolution, the package
read back) and on the budget's two sides (`steps.rs`). The figures are an upper estimate until the
owner's machine measures XGC (A1762 item 2); a refusal says so in its own words. Computing the
alternative draws the job once more, on the refusal path only.
