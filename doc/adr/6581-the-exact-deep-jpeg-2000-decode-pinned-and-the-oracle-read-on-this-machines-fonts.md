# 6581 — The exact deep JPEG 2000 decode pinned, and the oracle read on this machine's fonts

Session 2797. Status: **accepted**. Builds the owner's answer A2246 to Q2246 (ADR 6165's stage 3) and
the oracle re-measurement A2260 owes ADR 6517 (finding 2308-D01). `CLAUDE.md` principles 1, 3 and 5;
ISO 32000-2 §12.5.6.23, §7.4.9, §9.5 NOTE 5, §9.7.4.2, §10.3.1; ISO/IEC 15444-1 Table A.11, Tables
A.28 and A.29, E-2, G.1.2. ADRs 1714, 2470, 6165, 6517, 0962, 0133.

## 1. The pin

`hayro-jbig2`, `hayro-jpeg2000` and `hayro-ccitt` move together from `close2/hayro` `7e39af41` to
`5184ea7b9c9bf5812251179526ccbe9f6286be0e` (`quorra/t88-patches`), one source for the three as ADR
1714 requires. The new commit touches `hayro-jpeg2000/` alone — the other two trees are byte for byte
what they were — and its `hayro-jpeg2000/` is `doc/patches/hayro-jpeg2000-exact-reversible-decode.patch`
applied to `7e39af41`, licence links aside. It is offered upstream as LaurenzV/hayro#1970; the comment
above the pin in `Cargo.toml` says so, and the pin returns to a release when one carries it.

## 2. Stage 3: a reversible component read exactly to 38 bits, and the one integer no codestream states

- `pdf-sandbox` reads a component past `FLOAT_EXACT_BITS` (24) through `Image::decode_exact`, to Table
  A.11's 38 (`MAX_PRECISION`); a sample is carried in one to five bytes (`Raster::field_bytes`), so
  `Raster::sample` is `Option<u64>`. An irreversible (9-7) component past 24 bits is refused by name:
  ISO/IEC 15444-1 makes its reconstruction real-valued, and no exact path exists for it.
- `pdf-jpx-write` takes `u64` samples and states Table A.28's guard bits and Table A.29's exponent past
  31 bits. E-2 gives a coefficient at most 37 magnitude bits and a 38-bit 0's is −2^37 after G.1.2's
  shift, so that one value is `Error::Uncodable` by plane, index and depth.
- `pdf-transform` clears a 38-bit component's samples under the region to **1**, the owner's answer:
  2^−38 of the range from 0, nothing of what was there. The removal says so on the page: "§12.5.6.23
  and ISO/IEC 15444-1 E-2: image XObject N's 38-bit samples under the region were cleared to 1 rather
  than 0, because a 38-bit JPEG 2000 codestream states no 0 …". A 38-bit 0 the region does **not**
  reach is a sample §12.5.6.23 carries as the file states it and no 38-bit codestream can, so the page
  is refused by name (`first_unwritable_zero`, its four unit tests: no writer encodes a 38-bit 0, so no
  file reaches the refusal end to end).
- Tests: `a_32_and_a_38_bit_jpx_component_are_cleared_exactly_and_written_back` replaces the refusal
  past 24 bits the merge base asserted, so it is red there by that refusal;
  `every_depth_reads_back_exactly` runs 1 to 38. §12.5.6.23 stays `departed` until stage 4 (ADR 6165).

## 3. The oracle, before and after

Before is the merge base `96e5393b3` on a cold reference cache. Six pages left the held lists.

- **`issue9534_reduced.pdf` page 1, by the corners.** One line in `0 0 0 1 k`: our process black is
  (28, 27, 26) on the shipped press against the swatch's (35, 31, 32), which is `poppler`'s own table.
  With the swatch planted back into `CMYK_CORNERS` and nothing else changed, a filtered run agrees. Its
  two maximal consensuses now disagree about us (`poppler` and `mupdf` contradict, `mupdf` and
  `ghostscript` agree), so it is named in `AMBIGUOUS_DIVIDED_CONSENSUS`, the list the walk asks a divided
  page to be on, and its reading is a section of `AMBIGUOUS_DEVICE_CMYK_CONVERSION`'s note (§10.3.1:
  the destination profile is beyond the standard).
- **Five, by this machine's fonts, and nothing of ours.** `fonts-liberation` was installed here on
  2026-12-09 at 08:26, so fontconfig now answers Liberation Sans and Serif for Arial and Times New
  Roman where it answered URW's Nimbus faces. `poppler` asks fontconfig; `mupdf` and `ghostscript` use
  their own URW programs; ours is compiled in (ADR 0133). The control: the five through the oracle with
  `PDFREF_CACHE=off`, once with a `FONTCONFIG_FILE` rejecting Liberation's files and once without.
  Rejected, `ICC.1-2022-05.pdf` p1, `bug1050040.pdf` p1, `issue2840.pdf` p1 and
  `PDFBOX-5792-240045.pdf` p6 agree and `issue20453.pdf` p1 is not comparable, as held; with today's
  fonts each takes its new verdict; `mupdf`'s and `ghostscript`'s rasters are identical in both and
  only `poppler`'s moves. Placed by §9.5 NOTE 5's "availability of fonts in the PDF processor's
  environment": ICC.1 in `CONTRADICTED_SUBSTITUTED_FONT` (its section was already the mechanism),
  p6 beside pages 1 to 5 in `AMBIGUOUS_TEXT_AT_DOCUMENT_SIZE`, issue2840 in
  `AMBIGUOUS_SUBSTITUTED_FACE` (§9.7.4.2's non-embedded CIDFont), and the two pages we report on in
  `AMBIGUOUS_ON_A_PAGE_WE_REPORT`, issue20453 leaving `NOT_COMPARABLE_A_MARK_ONE_REFERENCE_DRAWS`
  because `poppler` now draws glyph indices into Liberation Sans for its unnamed glyphs.
- **Why the last walk did not see it.** `pdfref`'s cache key is the command line, the renderer's
  version and the document's digest. The machine's font set is in none of them, so a cache filled
  before 2026-12-09 kept answering with the old `poppler` raster; this round's cache was cold. The
  cache's module comment names the class ("a renderer whose output changes without its version string
  changing"); a font install is that class without a package of the renderer's moving. Clearing the
  cache after one, or a key that reads the font set, is the remedy, and the second is left.

After, on this tree with the cache the before walk filled (5926 of 6836 reference renders from it):
exit 0 over 1981 pages — 1034 agree, 47 contradicted, 839 ambiguous, 48 not comparable, 9 no render,
3 our geometry, 1 reference geometry — every page with the verdict it had before, and every held list
equal to the pages the walk puts in it. Per reference, `poppler`'s rasters are the only ones that moved
on the five; on `issue9534_reduced.pdf` it is ours, and `hayro`, which does not vote, is 8.58% of
channels from ours there against 5.49% to 6.66% from the three.

No expectation moved toward another renderer: each page is held where its clause and its control put it.

## 4. The corner figures in `oracle.rs`

Every figure the comments quote that is a function of `CMYK_CORNERS` is derived again from the shipped
table by its multilinear interpolation — the retired swatch reproduces each old figure exactly, which
is the check on the method — and then compared with our raster, never read off it: the ramp's
(127, 207, 241) at `c` = 0.5025, the bottle's (27, 30, 37), `issue269_1.pdf`'s (28, 27, 26) and
(32, 38, 98), the `k`-only page's (220.95, 220.80, 220.65) and (52.97, 52.08, 51.19). `issue269_1.pdf`'s
ink ladder is ours measured again (255 less the mean Rec. 709 luma, `examples/render_at`), 28.8101 to
28.8126. Three tables measured on the swatch — `type4psfunc.pdf`'s 125 points, `cmykjpeg.pdf`'s
pairs and `visibility_expressions.pdf`'s three variants — say so, and are left to be taken again.

## Consequences

- A 38-bit reversible component is redacted exactly; the one sample value no codestream states is
  either the cleared 1, said, or a refusal by name.
- The oracle's held lists are read on this machine's fonts; a font install is a reason to clear the
  reference cache before the walk that judges them.
