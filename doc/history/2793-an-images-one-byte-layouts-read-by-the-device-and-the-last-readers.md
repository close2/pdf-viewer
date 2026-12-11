# 2793 — An image's one-byte layouts read by the device, and the last readers taught

Lane 3, `round-2793` (`main` after 2787). ADR 6349's step 3, closed (ADR 6549).

**Census.** `Image::data` and `ImageSpec::data` marked `#[deprecated]` for one `cargo check
--workspace --all-targets --keep-going`: 309 uses in 104 files, every taught reader among them.
Untaught: viewer-gtk's `page::thumbnail`, viewer-qt's two panels (one helper now), viewer-ffi's
`Miniature` (it promises C RGBA8), pdf-transform's raster and both mask planes, viewer-core's
`transition::changes`, render-cpu's `shading::premultiplied` (now `draw_image`'s taught conversion).
The rest read rasters they built in four bytes, count bytes held, or were taught.

**Item 1.** A reader that hands four bytes on expands in the copy it makes anyway; one reading a
channel reads it in the stated layout, as pdf-model's mask readers do; a comparison compares
`rgba_samples`. **Item 2.** render-raster states the layout in the spec and keys uploads by
address, layout, grid and factors. raster-gpu holds `Grey` as an `R8` texture, expanded in
`image.wgsl` under a flag in its `Params` (160 bytes); `Coverage` is expanded and premultiplied in
the upload's own copy, a filtered coverage not being the twin's filtered paint; the reduction reads
both as `pdf_render` does, a mesh's raster expanded. raster-scene states `grey_sample`,
`coverage_sample` and `rgba_samples`, held to the caller's at every byte.

**Pixel proof.** Failing first against the untaught source: the six readers' twin tests,
raster-gpu's `a_one_byte_grid_reduces_as_its_twin`, render-raster's `one_byte_images` on the RX 580
("upload refused: image is 5x4 but carries 20 bytes"). After: grey and a faint coverage, magnified
under both samplers and reduced, at two scales, `max_error` 0; one coverage buffer under two paints,
0. The key planted without its layout, both two-paints tests named it (221 levels on the device).
Looked on the RX 580: `images_1bit_grayscale` (one-bit grey, three stencils), `bug1669099`.

**Walks.** Glyph walk Stage 5 (on `cache.rs`) re-read whole after each edit to the file, nothing
false, stamped on the final file. No ledger row moved (§8.9.5.3, §8.9.6.2–3, §11.6.5.2, §12.3.4,
§12.3.6, §12.4.4.2 `implemented`, §10.7.4 `departed`); no audit file edited.

**Gates.** `final.sh` on the final source, the nine crates touched and raster-scene's six other
users (its public surface grew), one stamp start to end: fmt 0, clippy 0, bins 0, Windows lint 0,
nextest 0 (3336 passed, 25 skipped; `audit-diff` 0 of an empty manifest), doc 0, fuzz 0, `corpus`
0, `raster_golden` 0 (974 held, 0 moved), `drawn_while_read` 0; `conformance` 100, 1 of 540: this
paragraph before its results, then 0, run alone on it. An earlier run failed fmt, clippy and the
Windows lint on this round's own lines; fixed, the script ran again whole.

**Left, in order.** (1) The writers: pdf-model writing `Grey` for one component and `Coverage` for
a stencil, measured on `PDFBOX-1350-0`. (2) ADR 6349's step 4.
