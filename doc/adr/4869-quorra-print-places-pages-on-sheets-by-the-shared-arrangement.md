# 4869 — quorra-print places pages on sheets by the shared arrangement, under the document's /PrintScaling

Session 2583. Status: **accepted**. RFC 0017 sections 4.2 and 6; ADRs 1180, 1204, 2840, 2919, 4339,
4546, 4870; ISO 32000-2 §12.2 Table 147.

## Context

`quorra-print` refused nine of RFC 0017 section 4.2's options as "a later phase" (`options.rs`'s
`LATER`). Five of them say where a page lands and on what: `--scale fit/actual/shrink`, `--n-up
1/2/4`, `--paper=auto`, `--tray`, `--collate`. The arithmetic for the first two already existed —
`viewer_host::printing`'s `Scaling`, `PagesPerSheet`, `cell` and the private `geometry` (ADRs 1180,
1204) — but in a crate `print-windows` does not depend on, and should not: `viewer-host` brings TLS,
IPP, sound and the script worker into a windowless printer. The XPS writer wrote one `FixedPage` per
document page at the page's own size, and its reader rejected any root canvas that was not the bare
flip into page units.

Table 147's `/PrintScaling` is "The page scaling option that shall be selected when a print dialogue
is displayed for this document", and the entry ends: "If the print dialogue is suppressed and its
parameters are provided from some other source, this entry nevertheless shall be honoured." A silent
job is exactly that case.

## Decision

1. **One arrangement.** `Scaling`, `PagesPerSheet`, `Cell`, `cell`, `placement` (the former
   `geometry`, now public with its `Placement`), `paper_for_page` and `PagePaper` move to
   `print_job::sheet`; `viewer_host::printing` re-exports them and keeps `placed`, which builds
   `viewer_core::Sheet` from `placement`. Every host and the windowless printer place a page by the
   same arithmetic; no copy exists in `print-windows`.
2. **The writer writes sheets.** `print_job::xps::write_sheets` takes `SheetToWrite`s — a size in
   points, `PlacedPage`s (page index, lower-left corner in points, scale), and an optional paper for
   the sheet's own ticket (ADR 4870). A sheet is one `FixedPage`; each page on it is a root canvas
   `a,0,0,-a,left,top` with `a` the scale times 4/3, so a command is still written in the list's own
   numbers. The pages of a sheet share one `FixedPage.Resources` dictionary, each page its own run of
   keys, and section 18.2's per-page limits (10 000 resources, 1 000 000 elements) are divided
   between them. `ContentBox` is the union of the placed pages' boxes. `write` is `write_sheets` with
   each page alone at its own size, and writes the same bytes as before (the existing suite passes
   unchanged). Every page must be on exactly one sheet (`WriteError::Placement`).
3. **The reader reads each root canvas as a page in its own space**, accepting any `a,0,0,-a,e,f`
   with `a > 0`, and says which sheet it was on (`ReadPage::sheet`). Check 3's text half therefore
   compares each field's area with the glyphs of its own page, unchanged, whatever the placement.
4. **The scale, in RFC 0017 section 4.3's order.** `--scale` where given, else the document's
   `/PrintScaling` (`None` is actual size), else this program's default, shrink to fit
   (`AppDefault`'s "the interactive PDF processor's default print scaling"). Where `/Enforce` names
   `/PrintScaling` and the reader's level for `OverridePreference` obeys it (`Event::Printing`'s
   `scaling_held`, ADR 2840), the document's scale stays and the report says `--scale` was not
   taken — the person's level decides, never the document alone.
5. **The paper the sheets are**: `--paper`, else the dialog's, else the queue's `DEVMODE` paper,
   where it is one of the six this tree has a size for. Where none is known (a dry run, a queue
   naming a paper by a number this tree does not size) each page is its own sheet at its own size,
   and the printer places it, as before; the report says so. `--n-up 2` or `4` divides one paper,
   so with none known, or with each page's own (ADR 4870), it is a usage error, status 2.
6. **Under `--choose`** the system dialog has no scale or pages-per-sheet control; the options and
   Table 147 decide as for a silent job.

## Left in `LATER`, each with its reason

- `--raster`: every page as the oracle's raster through the GDI raster transport (RFC 0017
  sections 3.1 and 3.8), which is phase 3's transport and is not built; the native route already
  draws a region as the oracle's raster where XPS cannot hold it.
- `--route auto/xps/gdi/ipp/raw`: only native XPS exists; each other route is a transport of its own.
- `--uri` and `--pdl`: the IPP route's printer and the raw route's page description language; they
  mean nothing until those routes exist.

## What this round leaves, and why

- §12.5.6.22's `FixedPrint` annotations are drawn against the page's `MediaBox` (Table 193's
  "not known" branch), because the job starts one interpretation with one `Sheet` before it knows
  each page's cell; positioning them in the cell needs a sheet per page at interpretation.
- Fallback regions are drawn at the job's resolution whatever the page's scale, so a page at half
  size carries twice the linear resolution it needs; correct, and costlier.
- The C ABI (`abi/`) has no setters for the new options yet.

## Consequences

Tests read the package's own numbers, not the reader's (record 2579's trap): `print-job`'s
`package_parts.rs` reads `FixedPage` `Width`/`Height`, both root `RenderTransform`s and the
`ContentBox` of a two-page sheet against values worked from section 10.3's 1/96 inch; `print-windows`'
`tests/placement.rs` reads the job's sheet on A4 two-up at `fit` and the `/PrintScaling /None`
placement, worked from ISO 216's A4. Each failed with the placement planted out. The Windows CI loop
prints a document two-up on Letter to "Microsoft Print to PDF" and checks the status and the file.
