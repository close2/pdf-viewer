# 6349 — A decode writes its raster where the list keeps it, and a stencil is a plane before the image

Session 2768. Status: **accepted**. Context: ADR 4485, ADR 5877, ADR 6310, ADR 6311, ADR 1469,
`CLAUDE.md` principle 3. Clauses: ISO 32000-2 §7.3.8.2, §8.9.6.3.

## The premise that did not hold

`RESIDENT_HEADROOM` keeps room for "the largest raster one decode makes before it is charged" (ADR
4485). The decode built that raster in a `Vec` and handed `pdf_render::Image` an `Arc<[u8]>`, and an
`Arc` keeps its counts in front of its samples, so it cannot adopt a `Vec`'s allocation: the
conversion copied, and the decode held its raster twice. An `/ImageMask` stencil on the image's grid
(§8.9.6.3) was decoded after the image as a raster of its own, and copied the same way: three
(ADR 6311).

## The decision

- **A route that builds a raster builds it in its `Arc`** (`image::unpack::shared_raster`, written
  through `Arc::make_mut`, which copies nothing while nothing else holds it): `unpack`'s four
  producers, which serve raw samples, every non-codec filter and the rows CCITT and JBIG2 deliver;
  JPX's conversion; and the combination on a finer grid. `SamplesOnGrid` carries the `Arc`, and
  `decode_parts` hands it on. A short raster paired with a mask is built on the dictionary's whole
  grid from the start (`Painting::whole_grid`), unpainted past the data as §7.3.8.2 leaves it,
  rather than grown after.
- **The stencil is reduced to its plane before the image's samples exist** (`mask::stencil_plane`,
  one byte a sample), and its answer is read after theirs, so the image's own refusal still comes
  first. It is applied as before: in place on one grid (ADR 6310), on the finer grid otherwise.
- **The headroom's figure stays one gibibyte**, and its comment now says what it holds and what it
  does not. A mask's plane beside the raster would make it five bytes a sample, 1.25 GiB at
  `MAX_SAMPLES`; that figure, and `pdf_font::MAX_OUTLINE_BYTES`'s "a sixteenth" which rests on this
  one, move together or not at all, and the round that closes the DCT copy below is the one to move
  them.

## Evidence

`tests/resident_headroom.rs` decodes a 2048 × 2048 RGB image in a child under the counting
allocator (ADR 4325) at exactly its raster, its grid's bytes and a mebibyte, and the same image
under a stencil of its grid at raster, plane, both grids and a mebibyte. Against the source before
this change both died at `memory allocation of 16777232 bytes failed`: the `Arc` copy of the
16 MiB raster. After: peaks of 29 366 495 of 30 408 704 and 34 316 491 of 35 127 296 bytes.

The witnesses, release `safedocs survey`, four threads, the sandbox worker beside it, peak resident
set, on a machine at load 250: `GHOSTSCRIPT-696257-0` 1407 → 1410 MiB, `1161228` 2502 → 2496,
`PDFBOX-1350-0` 2115 → 2100. **None of the three was set by the copies this removes.**
`GHOSTSCRIPT-696257-0`'s photograph is a `DCTDecode` frame, whose copy stays (below); the other
two are the resident rasters ADR 6311 describes.

## What a decode still holds beyond its raster, counted at `MAX_SAMPLES`

1. **A `DCTDecode` frame while it is copied**: 1 GiB. Its samples arrive in the buffer the sandbox's
   answer was read into (`pdf_sandbox::Jpeg::samples`, a `Vec`). Closing it needs
   `pdf_render::Image` to adopt a decoder's buffer, about seventy constructions in forty-one files
   across twelve crates, which is the same change a one-byte grey layout needs.
2. **The mask's plane**: 256 MiB, an `/SMask`'s opacity read beside the samples or a stencil's marks
   read before them.
3. **The combination on a finer grid** beside the image's raster: up to 1 GiB, as `combined_grid`
   admits.
4. **The filter chain's output** beside the raster: up to `Limits::max_stream_len`, 1 GiB.
5. **Rasters decoded ahead** (`AHEAD_BUDGET`, 128 MiB) and a picture kept at device scale, which the
   account never charges.

## A grey image at one byte a sample: designed, not built

The second half of the same question, measured first.
`crates/pdf-model/examples/image_component_census.rs` reads image dictionaries, decodes nothing, and
prices each image as it is held today, four bytes a declared sample. Images of one component —
`DeviceGray`, `CalGray`, a one-component `ICCBased` space, a stencil mask, a grey palette — are 44 %
of `doc/pdf.js/test/pdfs`'s 2.9 GiB, 53 % of every twentieth `safedocs` file's 169 GiB and 92 % of
`openpreserve`'s 50 GiB (four fifths of that one file). Stencil masks alone are 28 % and 17 %
of the first two, and most of these bytes are one-bit samples: 77 of 89 GiB in `safedocs`.
`PDFBOX-1350-0`'s 2.27 GiB is `DeviceGray` throughout; `1161228` and `GHOSTSCRIPT-696257-0` are RGB.
The census counts declared grids, refused ones included, so `tika-issue-tracker`'s sums, which a few
declarations far past `MAX_SAMPLES` swamp, are not read.

`pdf_render::Image` is built at about seventy places in forty-one files across twelve crates and is
read by every backend, so the change is larger than the round that measured it, and this is the
order to build it in.

1. **A storage type that adopts a decoder's buffer.** `Image::data` becomes a `pdf_render::Samples`
   over `Arc<Vec<u8>>`: `Deref<Target = [u8]>`, `From<Vec<u8>>` without a copy, and the pointer
   identity `resident.rs` and the device caches key on. This alone closes the `DCTDecode` copy
   above, and changes no pixel.
2. **A layout beside it**: `Rgba`; `Grey`, one byte a sample, opaque; and `Coverage`, one byte a
   sample of a stencil mask's coverage, painted with the stencil's paint as it is now. `pdf-model`
   writes `Grey` only where the converted colour is neutral by construction — `DeviceGray`,
   `CalGray`, an `ICCBased` space of one component whose per-level table answers R = G = B at every
   level, an `Indexed` palette of neutral entries — and only with no colour key, eager soft mask or
   `/Matte`, each of which needs the alpha. A packed one-bit layout would take the one-bit samples a
   further eight times down at the cost of every reader unpacking them; it waits for these two to be
   measured.
3. **Readers, the oracle first.** render-cpu reads `Grey` as `[g, g, g, 255]` at the sample fetch
   and the area average, so its pixels are byte-identical and `raster_golden` is the proof; then
   quorra's `R8` texture, vello's expansion at upload, print-job's grey PNG and the confined
   protocol's layout byte, each held by its own equality test against the processor lane.
4. **Then the headroom.** With the copy gone, `RESIDENT_HEADROOM` can be a raster and its plane,
   1.25 GiB, which moves `MAX_OUTLINE_BYTES`'s "a sixteenth" and owes the glyph walk's stages 1–4.
