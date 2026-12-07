# 4950 — A printed n-up sheet is checked cell by cell against the oracle laid at each cell, by similarity and by ink kept

Session 2593. Status: **accepted**. ADRs 4428, 4528, 4840, 4869, 4902.

## Context

ADR 4869's Windows CI loop prints the two-sizes document two to a Letter sheet at `fit` to "Microsoft
Print To PDF" and checked only that the spooler took the job. A printed sheet is one page with no
trace of the pages on it, so whether each page landed in its cell at the scale the arrangement states
can only be read from its pixels. Check 3's Windows half (`printed_check`) holds a printed page to a
structural similarity of 0.9 at 72 dpi and, for a page whose text must survive, to inking half the
pixels the original inks (ADR 4840).

## Decision

1. **The oracle at the placement.** `printed_sheet` draws each page of the first sheet as the job
   does — `Printing::Paper` with the cell as the target media and the page's scale (ADR 4902) — from
   `print_job::sheet::placement` and `cell` for the job's paper, count and scale, and
   `print_job::check::sheet::oracle_sheet` lays each at its cell's corner on white paper.
2. **Cell by cell.** `cells_compared` cuts each cell's rectangle from the printed sheet and the oracle's
   and compares the two, so that one cell's failure is not averaged away by the others.
3. **Two bands, both check 3's.** A cell holds at a structural similarity of `SIMILAR` (0.9) **and**
   inking `INK_KEPT` (0.5) of the pixels the oracle inks there. Similarity alone does not do it: the
   two-sizes document's first page drawn whole against its half-size cell read 0.913 — white under
   white — while keeping none of the oracle's 10 000 inked pixels. The three constants move from the
   example into the library, and `printed_check` uses them from there.
4. The sheet count is the pages over the pages a sheet, and the printed sheet must be the paper's size.

## Consequences

Unit tests on rasters of marks in no repeating order: a sheet printed as arranged holds in both cells;
the second page shifted 24 points, drawn at four fifths of its scale, or swapped into the first cell
fails that cell; a sparse page shifted 30 points fails by ink kept. Planted out — every cell read
through the first cell's rectangle — the shifted case passed and the test failed. The Windows CI loop
runs `printed_sheet two-sizes.pdf two-up.printed.pdf Letter 2 fit` after the two-up print.
