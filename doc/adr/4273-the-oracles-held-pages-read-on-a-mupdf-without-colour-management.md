# 4273 — The oracle's held pages, read on a `mupdf` without colour management

Session 2459. Status: **accepted**. Context: ADR 4264 (pages that turned with this machine's
references), ADR 0852 (the lists' earlier machine), ADR 0542 (a run judging on two readings), ADR
0717 and trap 9 (the pair that shares a glyph rasteriser).

**What turned, and the cause ADR 4264 did not name.** `pdf-model`'s `oracle` walk exits 101 with
fourteen pages "no longer contradicted". ADR 4264 put the difference on the references' versions.
It is also their *build*: Debian's `mupdf` 1.25.1 (`mupdf-tools 1.25.1+ds1-6+deb13u1`) is made
without colour management, and every `mutool draw` prints "warning: ICC support is not available",
in the walk's own `mupdf.log` beside each panel. Nine of the fourteen were convicted by `mupdf` and
`ghostscript` both carrying out §10.3's ICC route; on this `mupdf` that pair parts.

**Each page, to its clause** (pairs by `examples/compare_rasters` over the walk's artefacts):

- `calrgb.pdf` pages 1, 5, 11, 12 and `issue9940.pdf` page 1 — ambiguous. On page 1 ours and
  `poppler` are 1.60% of channels apart, `ghostscript` 11.39%/11.65% from them, `mupdf` 39.2% from
  all three; on `issue9940.pdf` every pair is 2.8–7.8% against 5%. §8.6.5.3 fixes the arithmetic,
  §10.3.1 leaves the destination: `AMBIGUOUS_CALRGB_TO_SCREEN`. `CONTRADICTED_CALRGB_TO_SCREEN` is
  empty and keeps its note.
- `function_based_shading_cmyk.pdf` pages 1 and 2, `postscript_type4_many_outputs.pdf`,
  `transparent.pdf` — ambiguous: `mupdf` against `ghostscript` 28.9%, 57.3%, 66.5%, 8.6%, all
  three references rendered (not ADR 0542's case). §10.3.2's NOTE: `AMBIGUOUS_DEVICE_CMYK_CONVERSION`.
  `type4psfunc.pdf` is still contradicted and stays.
- `visibility_expressions.pdf` — ambiguous: `poppler` carries out §8.11.2.2's `/VE`, the other two
  do not, and the press now parts those two. The press is what leaves every pair apart, so
  `AMBIGUOUS_DEVICE_CMYK_CONVERSION`; `CONTRADICTED_VISIBILITY_EXPRESSION` is empty.
- `issue3694_reduced.pdf` — ambiguous: `poppler` against `mupdf` is 9.75% and both draw 57 rows
  where ours and `ghostscript` draw 56. §10.7.1's NOTE: `AMBIGUOUS_GLYPH_SCAN_CONVERSION`.
- `ICC.1-2022-05.pdf` — agrees. Released from `CONTRADICTED_SUBSTITUTED_FONT`; its section stays.
- `issue6069.pdf`, `issue6108.pdf` — contradicted, and now on a page we report: since c77df9e2d
  (ADR 2898) a simple font with no `/Widths` is laid out by the resembling standard font and said.
  That is a commit, not a reference. `CONTRADICTED_ON_A_PAGE_WE_REPORT`, a choice (§9.5 NOTE 5 and
  Table 109's `/Widths`).

`WHOSE_DEPARTURE` loses the two emptied groups' rows.

**The versions, legible.** The walk printed each reference's version line and nothing else, so a
build without colour management was invisible. `READ_AGAINST` now names the three references the
lists were read on — `pdftoppm version 25.03.0`, `mutool version 1.25.1, without ICC support`,
`10.05.1` — and `identify` asks `mutool draw` of no document whether it prints that warning. The
walk prints each reference with the table's verdict, and every ratchet's failure message carries a
paragraph naming any reference that differs, so a page that moved with a reference reads as that.

**Rejected.** *Pinning a version*: the owner installs packages, and a reference is evidence at
whatever build is installed; the table is read against, not enforced, and a run on other references
still checks every list. *Holding two sets of lists, one per `mupdf`*: a second copy of eleven
thousand lines of argument for one build flag. *Leaving the nine contradicted*: the walk is held
against the machine it runs on (ADR 4264).
