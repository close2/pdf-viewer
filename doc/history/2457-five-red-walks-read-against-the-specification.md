# 2457 — Five red walks, read against the specification

Round 2457, in `pdf-viewer-lane4` on main at f4697c4a7, took the five corpus walks the orchestrator
found red on main and the post-merge train does not catch. ADRs 4263 to 4266.

- **`text_extraction`** (ADR 4263): `canvas.pdf` read back 0 of 182 words. Bisected with the
  `readback` example to 2ae60ea3e (audit 2180's B02, ADR 3429): a symbolic `TrueType` font's
  ignored `/Encoding` no longer names its codes, and `invert_charmap` then read the (3, 0)
  subtable's keys as characters, U+F001 on. Ours twice over: §9.6.5.4 makes those keys prefixed
  codes, and §9.10.2's closing permission is now spent on the producer's name for the code, below
  the program and above the code. `pdf-font`'s new test read `"\u{f001}"` before. The four
  documents read whole; the word-box floors rise 510 → 514 and 9708 → 9718; `issue18059.pdf`,
  hidden behind the judged floor since ce6bc1d8c (ADR 2948's `.notdef` advance, 26 × 3.652 pt),
  joins `SELECTION_BELOW_FLOOR` with that reading.
- **`oracle`** (ADR 4264): the three pages' verdicts are identical at b01e7576f, 1f31c23d9 and
  main, so no commit turned them; this VM's `poppler` 25.03 and `mupdf` 1.25.1 are older than the
  lists' 26.08.0 and 1.28.0. `knockout_smask.pdf` p1 is §11.4.6 (the pair composites the blue over
  the red), `text_field_own_canvas_calc.pdf` p3 §12.7.4.3 (mupdf now draws the replaced artwork),
  both the references' and in new groups; `freeculture.pdf` p2 goes to `CONTRADICTED_GLYPH_EDGES`
  (§10.7.1's NOTE). The walk still exits 101: fourteen pages are no longer contradicted on this
  machine's references, eleven of them ambiguous now, two contradicted on incomplete pages, one
  agreeing. Not reclassified here.
- **`raster_golden`**: `issue3885.pdf` p1 moved list only at 8d70bd70c (ADR 4183): the empty
  inner form's `/BBox` clip leaves the clip table and every command's chain is the same path list.
  Regenerated, one line.
- **`accessibility_census`** (ADR 4265): `IOGP-373-07-02-2026-07-v74.pdf` joined `doc/` on
  2026-11-28 with a `/StructTreeRoot`; thirteen whole-population floors move to one run's figures
  and the file is named in `RATCHETED_SPECIFICATIONS`. ADR 4263 raises field characters with
  extents 1592 → 1614.
- **`foreign_corpus`** (ADR 4266): no commit; `merge` has carried the second source's `/DA` since
  7f1f3f15f, and blanking it makes poppler 25.03's page identical. Table 224 gives `/DA` to
  variable text fields, so `checkbox_no_appearance.pdf` is held with that clause.

**Gates.** Over `-p pdf-font -p pdf-model -p viewer-core -p pdf-transform`: fmt 0, clippy
`-D warnings --all-targets` 0, the four `--bins` 0, nextest `--lib --bins --tests` 0 (6129
passed), rustdoc of `pdf-font` 0, `cargo test -p conformance` 0. Walks under the lock: `raster_golden`
0, `foreign_corpus` 0, `oracle` 101 (the fourteen above); `text_extraction` and
`accessibility_census` as the report states.

Left: the oracle's fourteen pages, each to its group under this machine's references.
