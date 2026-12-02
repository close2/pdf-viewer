# 4264 — Three oracle pages turned with this machine's references, not with a commit

Session 2457. Status: **accepted**. Context: ADR 0243 (a bound below the spread it was measured on),
ADR 0771 (the bound is not what varies, the consensus is), trap 9.

**What turned.** `pdf-model`'s `oracle` walk on main (f4697c4a7) names three pages newly
contradicted: `freeculture.pdf` page 2, `knockout_smask.pdf` page 1 and
`text_field_own_canvas_calc.pdf` page 3. A filtered run of the three (`PDFVIEWER_ORACLE_ONLY`,
the worker and the test built at each commit) gives **the same verdicts to the hundredth at
b01e7576f (2026-11-06), 1f31c23d9 (2026-11-16) and main**, and `raster_golden.tsv` holds
`knockout_smask.pdf`'s raster unchanged since 2026-10-26. No commit in the range moved a page, and
the oracle's held lists were last edited before the move to this VM. What differs is the references:
ADR 0852 records the lists' machine at `poppler` 26.08.0 and `mupdf` 1.28.0, and this one has
`poppler` 25.03, `mupdf` 1.25.1 and `ghostscript` 10.05.1, installed 2026-11-03 and not upgraded
since (`/var/log/dpkg.log`). The walk is a tier-3 merge walk that no single round ran here.

**Each page, taken to its clause rather than to the references.**

- `knockout_smask.pdf` page 1 — **the references'**, §11.4.6: in a `/K true` group "each individual
  element shall be composited with the group's initial backdrop". At the overlap `ghostscript` and
  this tree draw the blue at one half over the backdrop, (128, 128, 255); `poppler` and `mupdf`
  composite it over the red, (127, 0, 128). New group `CONTRADICTED_KNOCKOUT_UNDER_A_SOFT_MASK`.
- `text_field_own_canvas_calc.pdf` page 3 — **the references'**, §12.7.4.3: the `/NeedAppearances`
  regeneration replaces the stored `/Tx BMC … EMC` contents, which are the whole grey rectangle,
  with an empty field's. `mupdf` 1.25.1 now draws the rectangle as `ghostscript` does, so the page
  that was "a mark one reference draws" is convicted by two. New group
  `CONTRADICTED_NEED_APPEARANCES_REGENERATION`; its note is the one the old list carried.
- `freeculture.pdf` page 2 — **a choice**, §10.7.1's NOTE: "The specifics of the scan conversion
  algorithm are not defined as part of PDF." The pair now agrees with itself on this page under
  ADR 0243's bound, and ours is inside every bound but the differing fraction, which is
  `CONTRADICTED_GLYPH_EDGES`' shape; it moves there from `AMBIGUOUS_DENSE_TEXT_AT_BOOK_SIZE`.

**Rejected.** Re-banding: the bounds are the references' own spread and no bound moved. Treating the
VM's versions as the defect: a reference is evidence about our reading at whatever version it is,
and the lists are held against the machine the walk runs on.
