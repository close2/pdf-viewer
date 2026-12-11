# 6501 — An image's one-byte layouts read where `pdf-model` reads samples, and expanded at vello's upload

Session 2787. Status: **accepted**. Context: ADR 6349 (its design's step 3), ADR 6453, ADR 6413,
ADR 6310, ADR 1433. Clauses: ISO 32000-2 §7.3.8.2, §8.9.6.2, §8.9.6.3, §11.6.5.2, §12.3.4.

## The question

ADR 6453 named the readers left before a writer may hold an image one byte a sample, among them
`pdf-model`'s own as `thumbnail.rs` and `image/{cache,ahead,combine}.rs`, and `render-gpu`, which
hands vello an RGBA8 blob. Which of them read a sample, and what each does with one that stands
for four bytes.

## The population, from the compiler

A list of file names is a population somebody wrote down (trap 25). `Image::data` marked
`#[deprecated]` for one `cargo check -p pdf-model -p render-gpu --all-targets`, and unmarked
after, names every read of the field: it named the reads already known, and no pattern in either
crate destructures the field. In `pdf-model`'s production code, beside the producers:

- **Readers of a sample**: `image/combine.rs` (`MaskSamples::of_raster`,
  `combine_on_the_finer_grid`, `opacity_multiplied_in_place`), and three the list did not name —
  `image/mask.rs`'s stencil marks, `image/soft_mask.rs`'s `MaskPlane::of_decoded`, and
  `image.rs`'s `Parts::completed`. A writer of `Grey` for a `DeviceGray` soft mask, or of
  `Coverage` for an `/ImageMask`, meets each of them.
- **Readers of the bytes held**: `image/cache.rs`'s `Parts::bytes` and `content/resident.rs`'s
  account, each a measure of memory; `content/image.rs`'s `ImageMark::samples`, an allocation
  print-job compares through `Image::rgba_samples` (ADR 6453).
- `thumbnail.rs` and `image/ahead.rs` read samples in their tests only.

## The decision

- **A reader reads the layout where it reads a sample.** It matches the layout once and expands a
  byte with `SampleLayout::grey_sample` or `coverage_sample`, so each four-byte route is the code it
  was. `MaskSamples::held` says whether a mask's sample is a plane's opacity or a raster's sample in
  its layout (`MaskHeld`), and a raster's is handed on as the four bytes it stands for. The paired
  walk (ADR 1433) keeps a four-byte base and a mask held as it is handed; a one-byte base or raster
  mask takes the general walk, whose scale is then the identity. `opacity_multiplied_in_place`
  refuses a one-byte base, which has no alpha to write the product into. A stencil marks where the
  alpha of its stated sample is not zero, which under a faint paint is not wherever its coverage
  is; a mask's plane is its stated sample's first channel, a grey level's own byte.
- **A copy through `Image::rgba_samples` only where the answer needs a sample the layout cannot
  hold.** `Parts::completed` puts back the unpainted rows of a short raster (§7.3.8.2): a coverage
  of zero is transparent black, so a coverage raster is completed in its layout, and a grey layout
  states every sample opaque, so a grey raster is completed as four bytes. Nowhere else: the
  combination writes a new four-byte raster whatever its sources hold, and a four-byte copy of a
  source beside it would be a third raster, past ADR 6349's count of what a decode holds.
- **A table that names pixels by the samples' address carries the layout (ADR 6453); one that
  counts memory does not**, since a buffer read in two layouts is held once. The raster cache and
  the decodes ahead key on the *stream*, an input whose decode answers in one layout, and the answer
  carries it, so neither key changes: the decode-ahead test now compares whole rasters, layout
  included. `Parts::bytes` charges what is held, a quarter of the twin for a one-byte raster;
  `AHEAD_BUDGET` charges four bytes a sample before the decode has said which layout.
- **`render-gpu` expands at its upload, in one place.** `scene::uploaded` is where a
  `pdf_render::Image` becomes vello's `ImageData` — a page's image and the three shading rasters —
  through `rgba_samples().into_owned()`: vello reads RGBA8 alone, and the expansion costs what the
  copy into the blob cost.

## Evidence

Each reader is held by a test of a one-byte raster beside its twin, and each failed on the source
before: `image::tests::a_one_byte_raster_combines_as_its_twin` (as the base under a plane and as a
raster mask, on one grid and finer grids each way) and `a_short_one_byte_raster_is_completed_as_its_twin`,
`mask::tests::a_one_byte_stencil_marks_where_its_twin_does` (a quarter of the marks, before),
`soft_mask::tests::a_one_byte_raster_is_the_plane_of_its_twin`. `render-gpu`'s
`the_gpu_draws_a_one_byte_image_as_its_twin` draws grey and coverage magnified under both samplers
and reduced, at two scales, to a `max_error` of 0 against the twin on the same device; before, it
died in `Queue::write_texture`: "Copy at offset 0 for 80 bytes would end up overrunning the bounds
of the Source buffer of size 20". The paired walk's new guard planted out, the combination test
named it. No producer writes a one-byte layout, so `raster_golden` holds every raster digest.

## What is left, in order

1. The GPU lane's readers: `render-raster` maps the layout into `ImageSpec` and keys
   `caches.image` with it, and `raster-gpu` reads `Grey` as `R8`.
2. Readers no list has named, found by `grep` and so a floor: `viewer-gtk`'s `page::thumbnail` and
   `viewer-qt`'s page panel read §12.3.4's miniature in process as four bytes (the confined wire
   crosses as four, ADR 6453), and `pdf-transform`'s image extraction (`images.rs`) copies an
   image's samples as RGBA8. The marker above, over the workspace, closes that list.
3. Then the writers, on `PDFBOX-1350-0`; then ADR 6349's step 4, the headroom.
