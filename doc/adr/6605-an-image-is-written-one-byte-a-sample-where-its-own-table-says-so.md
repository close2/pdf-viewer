# 6605 — An image is written one byte a sample where its own table says so, and a stencil as its coverage

Session 2800. Status: **accepted**. Context: ADR 6349 (step 2's `pdf-model` half), ADR 6453, ADR 6501,
ADR 6549, ADR 6311, `doc/questions/Q2301`. Clauses: ISO 32000-2 §7.3.8.2, §7.4.8, §8.6.4.2, §8.6.5.2,
§8.6.5.5, §8.6.5.6, §8.6.6.3, §8.9.5.2, §8.9.6.2, §8.9.6.3, §8.9.6.4, §11.6.5.2.

## The premises that did not hold

1. **A space the standard makes grey need not convert grey here.** ADR 6349 counted `CalGray` among the
   colours neutral by construction, and §8.6.5.2 does make it one: the decoded A multiplies the white
   point, so the colour is the white point scaled. This reader's conversion through XYZ answers levels
   51, 170, 171, 238 and 239 one unit off in one channel under a D65 white and gamma 2.2 (51 → [48, 48,
   47]), and twelve levels under a D50 white and gamma 1.0. A one-component ICC profile on ICC.1:2022
   Annex F.2's gray-curve model is achromatic by the same argument, and Adobe's "Dot Gain 20%" answers
   seven of its 256 levels a unit off.
2. **`/DefaultGray` redirects a `DeviceGray` image.** `PDFBOX-1350-0`, ADR 6349's 2.27 GiB "`DeviceGray`
   throughout", states `/DefaultGray [/ICCBased 71 0 R]` in page one's resources, and by §8.6.5.6 all 45
   of the page's images (2445 × 4724, eight bits, `FlateDecode`) are converted through that profile,
   which is the "Dot Gain 20%" of premise 1. The dictionaries name `DeviceGray`; the samples are drawn
   in the profile's space, and its table refuses. The brief's main witness is therefore not moved here,
   and `Q2301` asks the owner whether such a grey may be written as one.
3. The brief's §11.6.5.3 does not exist: §11.6.5 has two subclauses, and `/Matte` is §11.6.5.2's
   Table 144.

## The decision

**A table decides, and a family only admits a space to be asked.** `crates/pdf-model/src/image/layout.rs`
holds four predicates, each under its clause, and a route asks them before it reserves a raster, so a
four-byte raster is never built and then shrunk:

- `alpha_left_alone`: nothing after the route writes the alpha — not §8.9.6.3's explicit mask, not
  §8.9.6.4's colour key, not §11.6.5.2's soft-mask image read eagerly, which is where `/Matte` lives. A
  soft mask combined at device scale is allowed; that combination reads one-byte bases already.
- `grey_family`: §8.6.4.2's `DeviceGray`, §8.6.5.2's `CalGray`, §8.6.5.5's one-component `ICCBased`
  space or its alternate, §8.6.6.3's `Indexed`; no other space is asked.
- `neutral_levels`: every level's four bytes, as the four-byte route computes them, are `[g, g, g, 255]`,
  so `Grey` holds that route's pixels exactly, by construction rather than by an argument about `f32`.
- `coverage_levels`: §8.9.6.2's two answers are the paint and nothing, so the stencil is
  `Coverage { paint }`.

A grey is written only where the data carries every sample of the grid: §7.3.8.2's short stream leaves
the rest unpainted, transparent black, which an opaque grey byte cannot state. A stencil's missing
samples are coverage 0, so it needs no such guard.

**The routes write the layout themselves**, with no four-byte raster between. `unpack_into` writes packed
runs at one byte from the per-level table the four-byte route fills its runs from, copies an eight-bit
grid whose every level is its own byte, and writes a sixteen-bit `DeviceGray` level by §8.9.5.2's map;
`dct::grey_frame` asks the four-byte route's own conversion of a 256-level strip and, where it is neutral,
takes the decoder's luminance channel (§7.4.8); `ccitt` and `jbig2` write a stencil's coverage; and
`mask::stencil_plane` takes a coverage raster over as its marks without a copy. JPX writes four bytes.

## Evidence

- **Tests.** Seven in `layout.rs`, a predicate or a refusal each. Eight in `image/tests.rs`, each written
  layout compared byte for byte with the four-byte route's raster of the same image: `DeviceGray` at every
  depth, `CalGray` exactly where its table answers grey, an sRGB grey profile (`Grey`) and a colourful
  `/Alternate` (`Rgba`), `Indexed` grey and colour, a stencil, a colour key and a short row, a mask that
  writes the alpha, a grey JPEG under five spaces and a colour one under one. One per backend draws the two images
  `tools/conformance/test-support/written_images.rs` decodes beside their twins, max error 0: render-cpu
  in `pdf-model`'s `written_one_byte`, the device in `render-raster`'s `one_byte_images`, vello in
  `render-gpu`'s `headless_gpu`, and print-job in `viewer-core`'s `print_written_images`, because
  print-job holds no document type. `raster_golden` holds every page.
- **Measured.** A release `safedocs composited --scale 1` of page one, `RAYON_NUM_THREADS=4`, the witness
  evicted from the page cache before each run, the process's `VmHWM` polled every 10 ms; the base's build
  and this one's, three rounds in that order and then four in ABBA order, so that a load drifting over the
  run falls on both. **The machine was under load from four other lanes** (load average 26 to 82), so the
  walls are noise and no regression or gain is read from them: in the first three rounds this build was
  the slower on `PDFBOX-1350-0` every time, and in the four ABBA rounds the faster every time.
  - `bug1795263.pdf` (pdf.js, chosen by a census of 937 files: 82 stencils on page one, 7 910 576 stencil
    samples): high-water 22 / 21 / 20 / 22 / 20 / 21 / 21 MiB before, 19 / 17 / 18 / 17 / 18 / 18 / 18
    after.
  - `PDFBOX-1350-0`: high-water 2089 to 2103 MiB before and 2096 to 2104 after, unchanged by premise 2.
    Walls 7.18 / 8.90 / 14.55, then 15.17 / 25.83 / 13.00 / 8.61 s before; 7.36 / 12.42 / 17.05, then
    9.69 / 9.86 / 10.53 / 7.64 after. The page takes the four-byte route it took before, and the work
    added is one 256-entry check an image.

## Consequences

- `PDFBOX-1350-0`'s 2.1 GiB waits on `Q2301`. Until it is answered the table's verdict stands, and no
  pixel moves.
- `RasterCache` keys a decoded raster on the fill colour (`tests/image_reuse.rs`), so one stencil drawn in
  two colours holds the same coverage twice; the paint now lives in the layout, and a coverage keyed
  without it is the next lever for stencils. `a_raster_is_not_shared_across_fill_colours` compares the
  two rasters' `rgba_samples`, because their bytes are now equal.
- ADR 6349 step 4, the headroom, is next.
