# 4902 — A print job's page is drawn against its own cell, at the resolution it lands at

Session 2587. Status: **accepted**. RFC 0017 sections 4.2 and 4.3; ADRs 1204, 2919, 4545, 4869;
ISO 32000-2 §12.5.6.22, Tables 193 and 194.

## Context

ADR 4869 placed `quorra-print`'s pages on sheets after every page had been interpreted: the job
started one print operation with one `viewer_core::Sheet` of no media at the job's resolution, drew
each page, and only then arranged the display lists' sizes onto paper. Two things followed, both
named there as left. §12.5.6.22's fixed print watermarks were drawn against the page's `MediaBox`
(Table 193's "\[i]f the dimensions of the target media are not known at the time of drawing")
although the job did know them; and under n-up the clause asks for more: "the annotations shall be
positioned as if the dimensions of the printed page were limited to a single portion of the page",
"at the specified size". And a page drawn at half size had its fallback regions cut from a raster
at the full job resolution, twice the linear resolution the paper receives.

## Decision

1. **The arrangement comes first, from `Query::PrintSize`.** The query answers each page's extent
   from its dictionary before it is drawn (ADR 2919's reason), so `arrange::sheets` takes the sizes
   and answers both the writer's sheets and, per page, a `PageMedia`: the cell in the page's own
   space and the page's scale, or no media where no paper is known.
2. **The cell is `print_job::sheet::Placement::media_in_page_space`**, moved out of
   `viewer_host::printing::placed` so that the windows' dialogues and the windowless job state the
   same rectangle by one function (ADR 4869's "no copy"). A page on its own paper (`--paper=auto`)
   is on media `[0 0 w h]`; a job with no paper known keeps Table 193's "not known".
3. **Each page is drawn after its media is sent**, as `Printing::Paper` where it differs from the
   page before's, so a run of pages on one paper states it once.
4. **The sheet's scale is the job's times the page's** — `viewer_host::printing::placed`'s
   arithmetic, now the job's too. `PrintPage`'s raster target, and with it every fallback region
   cut from it, is then at the printer's resolution on the paper: a page at half size costs a
   quarter of the pixels and lands at the same dots per inch.

## Consequences

`print-windows/tests/placement.rs` reads both from the package's own parts: the watermark's corner
on A4 at actual size and two-up at `fit`, worked from Table 194's `/H` and `/V` and ISO 216's A4;
and a fallback region's PNG width two-up against its width at actual size, bounded by the writer's
one-pixel widening. With the media planted out, both fail with the `MediaBox` numbers (277.638 for
238.110) and the full-resolution width (836 pixels for about 446).
