# 2372 — Page geometry and printing, audited

Round 2372 was read-only, on main at `82fb721b5`, and worked in the worktree `pdf-viewer-audit3`.
No `cargo` command ran (brief section 1). The findings are in
[`2372-page-geometry-and-printing-audit/findings.json`](2372-page-geometry-and-printing-audit/findings.json),
in 2370's schema: 2038's, with a severity, a failing test and a fix group added. Each finding gives
its file and line, the clause, the evidence, the failing test a fix round writes first, and the fix
group.

## What was audited

- **Page attributes.** `pdf_model::page`: the inheritance overlay (`/MediaBox`, `/CropBox`,
  `/Rotate`, `/Resources`), corner normalisation, `usable_media_box`, `build_page` (the crop,
  bleed, trim and art boxes intersected with the medium, the view and print pairs of §12.2's
  boundaries, `/Rotate` normalisation, `/UserUnit`), and `Page::render_for_printing`.
- **Page to device.** `content::displayed_size`, `base_transform` and `content_clip`, and
  `TargetSpec::for_page`'s pixel extent and flip (the rounding is a documented choice).
- **Annotations under view.** `annotation::view_flags` (`Text` always NoZoom and NoRotate, text
  markup never), `ViewGeometry::adjustment`, the magnification `viewer-core` hands in (logical
  pixels, divided by the display scale), `displayed` for print and screen (bit 3's three
  sentences, `NoView`, `ToggleNoView`).
- **Print.** `viewer-core`'s grant (`viewer/printing.rs`), `Open::page`, `print_page` and
  `PrintSize`, the on-screen cache and the read-ahead; `viewer-host::printing` (placement and
  defaults); the GTK host's operation and painting; the Qt host's job and `window.cpp`'s print loop;
  the FFI's `quorra_print_placed`; `viewer_preferences`' Table 147 print entries.
- **Clauses read in `doc/md/`.** Table 31 (`/CropBox`, `/Rotate`, `/UserUnit`), §7.7.3.4,
  §14.11.2.1, Table 396's `/CropBox` row, Table 147's `/ViewArea` to `/NumCopies` rows,
  Table 148's `/PrintScaling`, Table 167 bits 3, 4, 5, 6 and §12.5.3's NoZoom paragraph.

## What holds

- **Boxes.** Corners are normalised. The crop, bleed, trim and art boxes default as §14.11.2.1
  says and are intersected with the medium. An empty intersection clips everything while the
  shown area falls back to a box that has a size. The three non-inheritable boxes are read from
  the page alone. An unusable `/MediaBox` falls back to the ancestor's, and a missing one is
  reported.
- **Rotation and unit.** `base_transform` turns the page clockwise with exact matrices and
  applies `/UserUnit` last. `displayed_size` swaps the extents for 90 and 270. `/UserUnit` is not
  inherited, as Table 31 requires.
- **NoZoom and NoRotate.** The pivot is the rectangle's upper-left corner. The rotation
  counters the page's. The magnification is in logical pixels, so a HiDPI display draws the
  annotation sharper rather than smaller. No screen magnification reaches a printed page.
- **Print flag and NoView.** Bit 3 governs paper and is ignored where the annotation contains
  no appearance streams. `NoView` and `ToggleNoView` govern the screen only.
- **One boundary pair per purpose** in `Open::page` and `Query::PrintSize`. The Qt host's
  per-page path (the by-page-size box) uses it correctly. R01 and R02 are where the rest of the
  path does not.

## Findings

| id | severity | finding |
|---|---|---|
| R01 | high | Qt prints every page into the cell computed for page 0, so a page of another size or orientation is stretched. |
| R02 | medium | The on-screen page object is not rebuilt when printing starts. The read-ahead and the replacement `PrintPage` reuses then pair the view boundaries with the print ones. |
| R03 | medium | GTK has no fit and no centring. A page larger than the sheet is cut off without a word, and `AppDefault` is 100 %. |
| R04 | low | GTK's context is the printable area, not the sheet, so §12.5.6.22's media and the page's origin are off by the hard margins. |
| R05 | medium | A zero-area `/CropBox` on a page hides its ancestor's valid crop box, and the page is shown at the media box. |
| R06 | low | `/NumCopies` is not validated (zero, negative, two billion), and GTK passes `/PrintPageRange` pairs through unclamped where Qt clamps them. |

## Fix groups, in order

1. **G1-print-placement** (R01, then R03, R04). One per-page placement through
   `viewer_host::printing` for both hosts, from `Query::PrintSize`.
2. **G2-print-boundaries** (R02). Rebuild the cached page objects on a purpose change. R01's
   test also covers page 0 here.
3. **G3-page-boxes** (R05).
4. **G4-print-preferences** (R06).

## Overlaps, and what was not filed

- **Filed before, not filed again.** `/Rotate` not a multiple of 90 rounded down is 2194's M121
  and 2194-B07, now logged. Note for a later round: the rounding goes *down* (359 becomes 270, not
  0), and no comment states that as a choice. `/UserUnit` above 1000 silently becoming 1.0 is
  2194's M123. The NoZoom print leak is 1983's line 942. The code now passes no magnification for
  print, and a test exists. NoZoom and NoRotate hit-testing is 2175-B01, fixed.
- **Stated choices, not filed.** A page with no media box is drawn on A4 (ADR 0389). The fractional
  pixel extent rounds up and is anchored at the top-left (`pdf-render/src/backend.rs`). An export
  reads annotations as the screen does (ADR 1179). Text markup ignores NoZoom (ADR 0172).
  GTK's Duplex mapping (short edge to `Vertical`) was not checked against GTK's source.
- **Not read.** The Windows and macOS hosts' print code behind `viewer-ffi`, optional content's
  print usage (2343's), `pdf-transform`'s carrying of inherited attributes (2335's), and §12.9's
  measurement under `/UserUnit`.
