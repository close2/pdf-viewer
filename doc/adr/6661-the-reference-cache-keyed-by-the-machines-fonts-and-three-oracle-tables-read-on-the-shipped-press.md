# 6661 — The reference cache keyed by the machine's fonts, and three oracle tables read on the shipped press

Session 2807. Status: **accepted**. Takes the three items ADR 6581 left: the cache key reading the
font set, the three `oracle.rs` tables still measured on ADR 0009's swatch, and ADR 6165's stage 4.
`CLAUDE.md` principle 5; ISO 32000-2 §9.5 NOTE 5, §7.4.9, §10.3.1, §10.3.2, §12.5.6.23; ISO/IEC
15444-1 I.5.3. ADRs 0009, 0484, 2480, 6165, 6517, 6581.

## 1. The cache key reads the font set

`pdfref`'s key was the command line, the renderer's identity and the document's digest. A font
package installed on 2026-12-09 changed `poppler`'s fontconfig substitute with no byte of `pdftoppm`
changing, and a warm cache answered five pages with the old raster (ADR 6581 §3). The key now
carries one more field, `font_set::of_this_machine()`: a SHA-256 over

- every file `fc-list --format '%{file}\n'` names, by path, length and modification time; and
- every line `fc-conflist` prints (it marks whether each file is in force) with that file's
  **contents**, because the substitution rule that picks Liberation for `Arial` lives there.

**Chosen by measurement.** Reading the 138 font files' bytes (130 MB) costs about 0.7 s on a warm
page cache; the listing with each file's metadata and the configuration's contents costs about
0.1 s (three runs of the same work in a script: 124, 123 and 94 ms). A package install or removal
adds, removes or rewrites files, so a path, a length or a time moves; a font whose bytes change
with both preserved is not something a package manager does. Both tools run with the environment
the renderers inherit, so a `FONTCONFIG_FILE` that changes what `poppler` sees changes the key too.

- **Once per walk**: the digest is a `OnceLock` on the `Cache`, so a walk pays it once, on its first
  lookup, about a tenth of a second against a warm walk's tens of seconds.
- **Every reference's key reads it**, not only `poppler`'s: which programs consult fontconfig is a
  fact about their builds this crate would have to keep current by hand, and a key built from a
  remembered list is the failure the command-line half of the key exists to avoid. The price is
  that a font install re-renders `mupdf`, `gs` and `hayro` as well, once.
- **No fontconfig, no cache**: if either tool cannot run, the lookup falls through uncached, like a
  renderer that cannot be identified. Old entries are unreachable rather than wrong; `FORMAT` is
  unchanged because an entry's meaning did not change, only what it is filed under.
- Tests: `cache::tests::two_font_sets_give_two_keys_and_one_set_gives_one` (the key) and
  `font_set::tests::two_font_sets_give_two_digests_and_one_set_gives_one` (a font added, a file
  rewritten, a rule edited, a rule taken out of force; one set in another order or listed twice is
  one set).

## 2. Three tables, derived again from the shipped corners

Each expectation is computed from `CMYK_CORNERS` (ADR 6517) by its multilinear interpolation, then
compared with our raster, never read off it. The profiles go through `pdf_colour::icc::Profile::to_rgb`, and
the rasters are the walk's own 72-dpi panels.

- **The 125 points** (`CONTRADICTED_DEVICE_CMYK_CONVERSION`): 25 per shading on
  `function_based_shading_cmyk.pdf`'s `/Sh20`, `/Sh21`, `/Sh22` and page 2's `/Sh30` (a 5 × 5 grid at
  tenths) and on `type4psfunc.pdf`'s axial band (25 rows at `x` 300), each closed form evaluated at its
  pixel's centre. The corners interpolated there equal our raster on the four squares and are within
  one level on the band. The pairwise table now has ours 12 from `poppler` and 47 from `mupdf`,
  `ghostscript`, `hayro` and both profiles (by this tree's evaluator, `pdf_colour::icc`), and
  `poppler` 48 from that camp: three presses where the swatch made two camps.
- **`cmykjpeg.pdf`** (`AMBIGUOUS_DEVICE_CMYK_CONVERSION`): the corners over the photograph's samples,
  as the DCT decoder returns them under the identity `/Decode`, average (132.78, 137.16, 142.23) over
  the image and our raster (132.75, 137.00, 142.05). The six pairs' mean absolute errors were measured
  again: ours is nearest `ghostscript` (0.00193), and no longer nearer `mupdf` than `poppler` is
  (0.00218 against 0.00217), which the note now says.
- **`visibility_expressions.pdf`** (`CONTRADICTED_VISIBILITY_EXPRESSION`): the two §7.5.6 variants
  rebuilt, the second restating each `k` as the `rg` the corners give it. The `/VE` share of the
  differing fraction is 0.024 points, the press's 4.413, glyph edges 1.922; `/VE` owns 43.83 of the
  worst tile's 49.76. The gate line is the walk's on this tree.

No held list moved: the oracle walk on this tree exits 0 with every page where it was.

## 3. Stage 4 is a question, Q2308

A deep raw codestream of two, or five and more, colour components has no colour box, and the
redaction has to write one: I.5.3 requires a colour specification box in the JP2 header, and §7.4.9
limits a PDF's JPX data to the baseline plus enumerated CMYK (12) and CIEJab (19), of which none
describes two or five and more channels. The clause leaves the colour space undefined, so the choice
is the owner's: carry the source's raw codestream back as it was, state a vendor space, or keep the
refusal. `doc/questions/Q2308` asks it; §12.5.6.23 stays `departed`.

## Consequences

- A font install no longer needs a remembered `Cache::clear`: the next walk misses on every entry
  and re-renders, at a cold walk's cost, once.
- `oracle.rs`'s CMYK figures are all functions of the shipped corners now; none quotes the swatch
  except as `poppler`'s own table.
