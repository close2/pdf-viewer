# 2787 — An image's one-byte layouts read by `pdf-model`'s readers and at vello's upload

Lane 3, `round-2787` (`main` after 2781). ADR 6349's step 3, two of its readers (ADR 6501).

**Census.** `Image::data` marked `#[deprecated]` for one check of both crates, all targets: of the
brief's four files only `combine.rs` reads a sample, and three it did not name do — a stencil's
marks (`mask.rs`), a mask raster's plane (`soft_mask.rs`), a short raster's completion
(`image.rs`). No key in the four is built from the samples' address (the cache and the decodes
ahead key on the stream), so the planted key had no table; the resident account and print-job's
JPEG mark count memory or compare through `rgba_samples`, and carry no layout by right.

**Item 1.** `MaskSamples::held` (`Plane`, `Raster(layout)`): a raster's sample is expanded where it
is read, never copied (a four-byte copy is a third raster beside ADR 6349's two); the paired walk
keeps four-byte bases and masks held as handed; `opacity_multiplied_in_place` refuses a one-byte
base. `marks_of`, `of_decoded` read the stated sample. `completed` keeps a coverage in its layout
and copies grey to four bytes, the one `rgba_samples` copy: an unpainted row needs an alpha.
`Thumbnail::image`, `Parts::bytes`, `AHEAD_BUDGET` say what they hold; the decode-ahead test
compares whole rasters. **Item 2.** `render-gpu`'s `scene::uploaded`, the one place an `Image`
becomes vello's (a page's, three shading rasters), expands through `rgba_samples().into_owned()`.

**Pixel proof.** Failing first: the four `pdf-model` tests (a quarter of the marks, a quarter of the
plane, a base read at stride four, an inconsistent completion), and render-gpu's
`the_gpu_draws_a_one_byte_image_as_its_twin` in `Queue::write_texture` ("Copy at offset 0 for 80
bytes would end up overrunning the bounds of the Source buffer of size 20"); after, grey and
coverage, magnified both ways and reduced, at two scales, draw at `max_error` 0 from their twins.
`lies_as_handed` planted out, the combination test named it. Looked: `issue4246`, `smaskdim` p. 1.

**Walks.** Page walk Stage 1, glyph walk Stage 5 re-read whole, neither stating a sample: stamped.
No ledger row moved (§7.3.8.2, §8.9.6.2–3, §11.6.5.2, §12.3.4 `implemented`); no audit file edited.

**Gates.** `final.sh`, 3 crates, one stamp start to end: fmt 0, clippy 0, bins 0, Windows lint 0,
nextest 0 (4753 passed, 49 skipped; `audit-diff` 0 of an empty manifest), doc 0, `corpus` 0,
`raster_golden` 0 (974 held, 0 moved), `drawn_while_read` 0; no public type changed, so no fuzz.
`conformance` 100, 2 of 540: this paragraph before its results, and the repair census on a marker
below `four_bytes`'s `.ok()`; the marker moved above it (a comment), then 0.

**Left, in order.** (1) render-raster's `ImageSpec` layout and `caches.image` key; raster-gpu's
`R8`. (2) Readers no list named, by grep: viewer-gtk's `page::thumbnail`, viewer-qt's page panel,
pdf-transform's `images.rs`; the marker over the workspace first. (3) The writers. (4) Step 4.
