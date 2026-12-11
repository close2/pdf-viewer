# 6453 — An image's sample layout named, and its readers taught before any writer uses it

Session 2781. Status: **accepted**. Context: ADR 6349 (its design's steps 2 and 3), ADR 6413 (step
1), ADR 0025, ADR 0297, ADR 1022, ADR 1457, ADR 4426. Clauses: ISO 32000-2 §8.9.5, §8.9.6.2,
§10.7.4.

## The question

ADR 6349 designed a grey image at one byte a sample and a stencil's coverage at one byte a sample,
and ADR 6413 took its first step. A one-byte raster that `pdf-model` writes is misread by every
reader that still takes four bytes a sample, so the order that moves no pixel is the layout first,
written as four bytes everywhere, then each reader, then the writers — and a writer may not start
while one reader is left.

## The decision

- **`pdf_render::SampleLayout`** — `Rgba`; `Grey`, a level opaque; `Coverage { paint: [u8; 4] }`, a
  stencil's coverage of the page in its paint — is `Image::layout`, beside the samples it describes.
  `raster_scene::SampleLayout` states the same three, because `raster-scene` depends on nothing of
  the caller's, and is `ImageSpec::layout`. Every producer writes `Rgba`, so nothing draws
  differently; `raster_golden`'s list digests move by the field's name in the list's `Debug` text.
- **What a one-byte sample is, stated once**: `SampleLayout::grey_sample(g)` is `[g, g, g, 255]`;
  `SampleLayout::coverage_sample(paint, c)` is `paint` with its alpha scaled by `c / 255`, rounded
  to nearest, and a coverage of zero is `[0, 0, 0, 0]` — transparent *black*, because that is what
  `image::unpack::sample_rgba` writes where a stencil's bit does not paint, so a coverage is the
  bytes the four-byte stencil raster held, not merely the same premultiplied pixel. The paint is
  the four bytes that route writes (`channel(fill.*)`), for the same reason.
- **A buffer read in two layouts is two images.** A coverage plane painted in two colours may share
  its bytes, so every table that holds samples by their address takes the layout beside it:
  `render-cpu`'s reduced-image memo and print-job's PNG parts do now.
- **The area average reads every layout as the four bytes it stands for and writes `Rgba`.** A grey
  block's mean is grey and could have stayed one byte, but a coverage block whose alpha rounds to
  zero over painted samples is the paint at no alpha in its twin's reduction and transparent black
  as a coverage of zero: one pixel, two sets of bytes. Writing four bytes keeps "the twin's bytes"
  a statement about bytes, and costs little: a reduced raster is under four samples a device pixel
  (`IMAGE_BUDGET`'s derivation). A grey band's column sums are one lane rather than four; its
  three colour sums are that one sum and its alpha sum 255 a sample, so each cell is its twin's.
- **Readers taught, the oracle first.** `render-cpu`: the pixmap a drawn image is premultiplied
  into, §10.7.4's pixel centres (`centres.rs` samples a one-byte image in its own bytes, every
  centre's index clamped to the grid, and expands the chosen ones), the memo's key. `print-job`'s
  XPS path: a grey image is a grey PNG, a coverage an RGBA one; `classify`'s transfer tables keep a
  grey image grey where the three agree and map the four bytes otherwise; the JPEG passthrough
  compares its decode with `Image::rgba_samples`; the PNG reader reads grey back. The confined
  wire: a layout tag after the alpha tag, a coverage's paint after it, the samples held to it by
  `Image::is_consistent`; §12.3.4's thumbnail panel crosses as four bytes, a few thousand samples
  whose layout would be a byte an untrusted side could contradict.

## What is not taught yet, and what that makes the next round's

The GPU's readers — `render-raster` (which writes `Rgba` at every `ImageSpec` it builds, and keys
`caches.image` by address alone), `raster-gpu`, and `render-gpu`, which asks
`Image::is_consistent` (true of a one-byte image now) and then hands vello an RGBA8 blob — and
`pdf-model`'s own (`thumbnail.rs`, `image/{cache,ahead,combine}.rs`). No producer writes a one-byte
layout, so none of them can meet one. **The writers start only after every one of these reads the
layout**, each held by its own equality test against the processor lane.

## Evidence

Each reader is held by a test that draws a one-byte image beside its twin built from the stated
expansion: `render-cpu`'s `all::one_byte_images` (bilinear, centres, area average, a turned grid, a
coverage plane under two paints in one list), `pdf-render`'s `sample_layouts` (both of the average's
routes, opacity, consistency), `print-job`'s `image` tests, `viewer-confined`'s frames and
display-list tests. `raster_golden` holds every raster digest; its list column moved by the field.
