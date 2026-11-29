# 2372 — Page geometry and printing, audited

A read-only round on main at `82fb721b5`, worked in the worktree `pdf-viewer-audit3`. It built
nothing. It audited which page box is displayed and printed and how the others clip it, inheritance
of page attributes, `/Rotate` and `/UserUnit`, NoZoom and NoRotate annotations, the device-pixel
mapping, and the print path from `viewer-core`'s grant through `viewer-host` to the GTK and Qt
hosts. The review is `doc/reviews/2372-page-geometry-and-printing-audit.md`. Its findings are in
`doc/reviews/2372-page-geometry-and-printing-audit/findings.json`: 6 findings, 1 high, 3 medium and
2 low.

- **R01.** Qt prints every page into page 0's cell, so a page of another size or orientation is
  stretched.
- **R02.** The on-screen page object is not rebuilt when printing starts. The read-ahead, and the
  replacement `PrintPage` reuses, pair the view boundaries with the print ones.
- **R03, R04.** GTK neither fits nor centres, so an oversize page is cut without a word. Its
  context is the printable area rather than the sheet.
- **R05.** A zero-area `/CropBox` hides the ancestor's valid crop box.
- **R06.** `/NumCopies` is not validated, and GTK passes page ranges through unclamped.

Reviews 1983, 2038, 2175, 2194, 2239 and 2343 were checked for overlap by one Sonnet subagent.
`/Rotate` rounding and the `/UserUnit` bound (2194 M121 and M123) were already filed, and are not
filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
