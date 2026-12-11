# 6413 — An image's samples are a `Vec` the display list shares

Session 2776. Status: **accepted**. Context: ADR 6349 (its design's first step), ADR 6310, ADR 6311,
ADR 4485, ADR 0795, ADR 0607. Clauses: ISO 32000-2 §7.4.8, §8.9.5.

## The question

ADR 6349 left one raster this tree still copied: a `DCTDecode` frame's samples arrive in the `Vec`
`pdf_sandbox` decodes them into (`pdf_sandbox::Jpeg::samples`), and `pdf_render::Image::data`
was an `Arc<[u8]>`, which keeps its counts in front of its bytes and so cannot take a `Vec`'s
allocation over. The decode held the frame twice while it was copied: a gibibyte beside the account
at `MAX_SAMPLES`. Its design named the remedy, a storage type that takes a decoder's buffer over,
sketched as a newtype `pdf_render::Samples` over `Arc<Vec<u8>>`.

## The decision

- **`Image::data` is an `Arc<Vec<u8>>`**, and so are the two fields that share it by identity:
  `pdf_render::ImageMark::samples` and `raster_scene::ImageSpec::data`. A decoder's `Vec` becomes the
  samples as it is (`Arc::new(samples)` in `image::dct::samples_of_frame`); every route that builds
  its raster in `unpack::shared_raster` builds it in the same type and writes through
  `Arc::make_mut`, which copies nothing while it holds the only handle.
- **No newtype.** What every holder of the samples does with them is `Arc`'s own vocabulary, and a
  newtype would have to offer each again: the resident account and the device caches key on
  `Arc::as_ptr` and pin with `Arc::clone`, the explicit mask's multiply writes through
  `Arc::get_mut`, print-job's passthrough matches marks by `Arc::ptr_eq`, and the confined
  protocol interns by `Arc::downgrade` into its generic `Pool<T>`. `Arc<Vec<u8>>`'s `Debug` and
  `PartialEq` read the bytes as `Arc<[u8]>`'s did, so a display list prints the same text, which
  `raster_golden` digests. `pdf-model` already has a `Samples` (the sample format `unpack` reads);
  the sketch's name would have given its image module two. `pdf_syntax::SharedBytes` holds a host's
  `Vec` the same way for the same reason (ADR 0795).
- **The cost**: one pointer between the handle and the bytes, followed once per read of an image's
  samples; and a `Vec`'s capacity past its length is held but not charged to the account. None of
  the producers leaves any: the confined protocol reads samples with `try_reserve_exact`,
  `shared_raster` collects an iterator of exact length, and the other producers allocate the
  raster's exact size.
- **The scope is the image's samples.** An eager soft mask's plane (`soft_mask::MaskPlane`) stays an
  `Arc<[u8]>`, and a `DCTDecode` mask's frame is still copied into it: the plane is handed to
  `SoftMaskAtDeviceScale::grey_plane`, whose field also carries a stream's own `Arc<[u8]>` bytes,
  so retyping it moves the copy rather than removing it. That is ADR 6349's item 2, the mask's
  plane, and stays with it.

## Evidence

`tests/resident_headroom.rs`'s `a_dct_frame_is_held_once` decodes a 2048 × 2048 `DeviceGray`
`DCTDecode` image in a child under the counting allocator at exactly its raster and a mebibyte.
With the old copy planted back (`Arc::new(samples.to_vec())`, the `Vec` dropped after) it dies at
the copy's allocation; as built it passes. `raster_golden` holds all 974 first pages' raster and
display-list digests unchanged. The witness `GHOSTSCRIPT-696257-0` (release `safedocs survey`,
four threads, the sandbox worker beside it, peak resident set, three runs each): 1401, 1373 and
1385 MiB before, 1402, 1316 and 1409 after — unchanged within the runs' spread. **The copy did not
set the witness's peak**, as ADR 6349 found of its own copies: the frame is a baseline one of
11 342 × 9 938 samples in three components, its raster 450 MB and the copy as much again for a
moment, and something else holds more at once. What that is wants a heap profile, which this round
did not take.

## What is left of ADR 6349's design

Step 2, the `Grey` and `Coverage` layouts; step 3, each backend reading them; step 4, the headroom
moved to a raster and its plane with `MAX_OUTLINE_BYTES` and the glyph walk's stages 1 to 4.
