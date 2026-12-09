# 5559 — A printed page is placed by its own extent in the Qt window

Session 2669. Status: **accepted** and **built**. Context: ISO 32000-2 §7.7.3.3 (Table 31's
`/MediaBox`, `/CropBox` and `/Rotate`), §12.5.6.22; review 2372 finding R01; ADRs 1203, 1204, 2919.
Code: `crates/viewer-qt/src/host/printing.rs` (`Host::print_page_cell`, `Arrangement`,
`PrintJob::sheet_by_cell`), `crates/viewer-qt/src/bridge.rs`, `crates/viewer-qt/cpp/window.cpp`
(the print loop). Test: `viewer-qt` `host::tests::each_printed_page_is_placed_by_its_own_extent`.

## Context

The Qt window laid a print job out from one page's size: `PrintJob::page` was `PageGeometry(0)` at
the grant, `print_paper` stated §12.5.6.22's sheet for it once, and `print_cells` gave every page of
the job the cells computed for it. `window.cpp` then drew each page's raster into that cell with
`QPainter::drawImage`, which scales an image to fill the rectangle it is given. A landscape page in
a portrait document, or an A3 insert among A4 pages, was stretched out of shape without a word, and
the watermark sheet the core placed it against was page one's. Table 31 gives every page its own
media box and rotation, so a page's shape on paper is that page's to state.

## Decision

1. **Each page asks for its own cell before it is drawn.** `print_paper` keeps the paper and the
   arrangement the dialogue settled on (`Arrangement`), and `print_page_cell(page, index)` places
   that page by `Query::PrintSize(page)` — the page's print boundary, which is what the core
   provides for printing — on that paper, at its index on the sheet.
2. **The sheet reaches the core first, where it changed**: the same §12.5.6.22 statement ADR 2919
   made for a page on paper of its own size, now for a page in a cell of its own size, held once per
   run of pages of one shape (`sheet_by_cell`).
3. The job-wide `print_cells` stays for what it answered before the loop: whether the paper has a
   printable extent at all, and how many cells a sheet has. An empty cell draws nothing.

The dialogue's opening state still shows page one's extent; it is a preview of the job, not a
placement.

## Consequences

- No page is stretched: its cell has its own aspect, shrunk or fitted as the dialogue chose.
- Two up with pages of different shapes puts each in its half of the sheet at its own shape, which is
  what `print-windows`' `arrange` already did per page.
- The C++ side asks one more bridge call per page, which the page's draw dwarfs.
