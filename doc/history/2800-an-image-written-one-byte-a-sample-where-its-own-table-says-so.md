# 2800 — An image written one byte a sample where its own table says so, and a stencil as its coverage

Lane 3, `round-2800` (`main` after 2793), two parts. ADR 6349 step 2's `pdf-model` half: ADR 6605, Q2301.

**The writers.** `image/layout.rs` asks four predicates, each under its clause: `alpha_left_alone`
(§8.9.6.3, §8.9.6.4, §11.6.5.2), `grey_family` (§8.6.4.2, §8.6.5.2, §8.6.5.5, §8.6.6.3), `neutral_levels`
(every level of the four-byte route's own table `[g, g, g, 255]`) and `coverage_levels` (§8.9.6.2); a grey
needs every sample carried (§7.3.8.2). `unpack_into`, `dct::grey_frame`, `ccitt`, `jbig2` and
`mask::stencil_plane` write the layout with no four-byte raster between; JPX stays four bytes.

**Premises that did not hold.** `CalGray` is grey by §8.6.5.2 but not in this conversion (levels 51, 170,
171, 238, 239 a unit off, D65, γ 2.2). `PDFBOX-1350-0` is not drawn `DeviceGray`: page one's `/DefaultGray`
(§8.6.5.6) sends its 45 images through Adobe's "Dot Gain 20%" (an Annex F.2 curve, no LUT), whose levels
37, 49, 87, 106, 195, 206, 226 come back a unit off; a probe decoding a 256-level row under the page's
resources found 8 374 of the page's 519 758 100 samples at them. Q2301 asks whether such a grey may be
written as one (suggested: option 2). The brief's §11.6.5.3 does not exist; `/Matte` is §11.6.5.2's.

**Tests.** Seven in `layout.rs`; eight in `image/tests.rs`, each layout byte-equal to the four-byte route's;
one per backend over `tools/conformance/test-support/written_images.rs`'s decoded grey and stencil beside
their twins, max error 0: render-cpu (`pdf-model`'s `written_one_byte`), the device (`render-raster`'s
`one_byte_images`), vello (`render-gpu`'s `headless_gpu`), print-job (`viewer-core`'s
`print_written_images`; print-job holds no document type). `image_reuse` and `matte_routes` read
`rgba_samples`; `hostile_budgets`' fixture has a non-grey palette, so its arithmetic stands. Lane 7's
`pdf-transform` `tests/redact.rs:470` reads `.data` as four bytes: a patch in the report mends its 18 tests.

**Numbers** (release `safedocs composited`, page one, cold, `VmHWM`; base and this build alternating,
three rounds then four ABBA; load 26 to 82, so the walls are noise and claim nothing): `bug1795263.pdf`'s
82 stencils 20–22 MiB before, 17–19 after; `PDFBOX-1350-0` 2089–2104 MiB both. **Looked**:
`images_1bit_grayscale.pdf`, `bug1795263.pdf` (beside poppler's). **Walks**: `how-a-page-lands-on-the-
screen.md` Stage 1 re-read whole, nothing false, stamped. No ledger row moved; no audit file edited.

**Gates.** `final.sh` on the final source, one stamp start to end: fmt 0, clippy 0, bins 0, Windows lint 0,
nextest 100 (6987 run, 6969 passed; the 18 failed are the redact tests above, `audit-diff` 18 new of an
empty manifest), doc 0, conformance 0, `corpus` 0, `raster_golden` 0 (974 held, 0 moved),
`drawn_while_read` 0. A first run also failed doc, two censuses, three `pdf-model` tests and
`raster_golden` (140 pages moved in the list only, pixels held; re-recorded); fixed, it ran again whole.
This record came after: conformance alone on it, 2 of 540 (length, a path outside the tree), 1, then 0.

**Left, in order.** (1) The redact patch, at the merge or by lane 7. (2) Q2301, then `PDFBOX-1350-0`'s
1.45 GiB. (3) A stencil's coverage keyed in `RasterCache` without its paint. (4) ADR 6349 step 4.
