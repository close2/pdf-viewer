# 6549 — The device reads an image's one-byte layouts, and the census closes the list of readers

Session 2793. Status: **accepted**. Context: ADR 6349 (its design's step 3), ADR 6453, ADR 6501,
ADR 4401, ADR 1493, ADR 1287. Clauses: ISO 32000-2 §8.9.5.3, §8.9.6.2, §8.9.6.3, §10.7.4,
§11.6.5.2, §12.3.4, §12.3.6, §12.4.4.2.

## The question

ADR 6501 left two things before a writer may hold an image one byte a sample: the GPU lane's
readers — `render-raster`, which states `Rgba` in every `ImageSpec` and keys its uploads by the
samples' address, and `raster-gpu`, which uploads four bytes a texel — and the readers no list
had named. Which reads are left, and how does the device read one byte a sample.

## The population, from the compiler

`pdf_render::Image::data` and `raster_scene::ImageSpec::data` marked `#[deprecated]` for one
`cargo check --workspace --all-targets --keep-going`, and unmarked after: 309 uses in 104 files,
every reader the earlier rounds taught among them, so the instrument fires. (The check ran in a
target directory of its own, at its canonical path: `viewer-qt`'s generated moc file includes its
header by a path relative to the target directory, which a symbolic link in that path breaks.)
Production reads, by what reaches them:

- **A decoded image, and so taught here**: `viewer-gtk`'s `page::thumbnail` and `viewer-qt`'s
  `page_row` and `attachment_preview` (§12.3.4's and §12.3.6's miniatures, handed to a toolkit as
  RGBA8); `viewer-ffi`'s `Miniature::{info, copy}`, which promises its C caller RGBA8;
  `pdf-transform`'s `images.rs`, which writes a decoded image's raster and reads a soft mask's
  plane (§11.6.5.2) and a stencil's (§8.9.6.3); `viewer-core`'s `transition::changes`, whose
  `Faces::new` takes any image; `render-cpu`'s `shading::premultiplied`, a second copy of the
  conversion ADR 6453 taught `draw_image`, now the same function.
- **The device**: `render-raster`'s `scene::vocabulary::spec` and `caches.image`'s key;
  `raster-gpu`'s `textures::write_samples`, its mesh texture and `raster::reduce`.
- **Already right**: `pdf-render`'s own methods (ADR 6453), `pdf-model`'s readers (ADR 6501),
  `render-cpu`'s image, centres and memo, `print-job`, the confined wire, `render-gpu`'s upload;
  `viewer-ui`'s `wraps_exactly`, which asks whether an image is `wrap`'s four-byte output and so
  is right to answer no for a one-byte image; and every count of the bytes held. Every other use
  is a test or an example reading a raster it built in four bytes, or a producer.

## The decision

- **A reader that hands four bytes on expands in the copy it makes anyway** (`rgba_samples`);
  one that reads a single channel reads it in the stated layout, as `pdf-model`'s
  `MaskPlane::of_decoded` and `marks_of` do; one that compares two pictures compares their
  `rgba_samples`, which borrows a page's raster.
- **`render-raster` states the image's layout in the spec, and the upload's key holds it**:
  address, layout, grid, factors. A stencil's coverage holds no colour, so two stencils over one
  buffer share their `Arc` and differ only in the paint the layout carries.
- **A grey image stays one byte a texel on the device**: an `R8Unorm` texture written out of the
  image's bytes where they lie, which `image.wgsl` reads as `[g, g, g, 1]` under a flag in its
  `Params` (now 160 bytes). A level is each colour channel of its four-byte twin and the twin's
  alpha is whole, so either sampler returns what it returns for the twin.
- **A coverage is expanded on the processor, in the copy the upload already makes to
  premultiply.** The twin's texel is the paint premultiplied by `round(a·c/255)`, rounded per
  texel, and the linear filter interpolates texels: filtering `c` and scaling the paint after it
  rounds neither, so it is not the twin's page. The reduction reads each layout as `pdf_render`
  does, statement for statement (a grey band in one lane, a coverage block by the general
  arithmetic), and writes four bytes; a mesh's raster is expanded where its texture is made.
- **`raster-scene` states what a one-byte sample is**, `grey_sample` and `coverage_sample` and
  `rgba_samples`, the caller's statements again, because it depends on nothing of the caller's;
  `render-raster` holds the two equal at every level and coverage.

## Evidence

Every reader is held by a test of a one-byte image beside its twin, each failing on the tree
before: the six of item one, `raster-gpu`'s `a_one_byte_grid_reduces_as_its_twin`, and
`render-raster`'s `one_byte_images` on the RX 580 — grey and a faint coverage magnified under
both samplers and reduced, at two scales, at a `max_error` of 0; one coverage buffer under two
paints, at 0. Before, the device refused the upload: "image is 5x4 but carries 20 bytes". The key
planted without its layout, the two-paints test named it. No producer writes a one-byte layout, so
`raster_golden` holds every raster digest.

## What is left, in order

1. The writers, now that every reader reads the layout: `pdf-model` writing `Grey` for an image
   of one component and `Coverage` for a stencil, measured on `PDFBOX-1350-0`.
2. ADR 6349's step 4, the headroom.
