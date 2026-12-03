# Review 2493 — the image decoders, audited for what a hostile image can make them do

2026-12-03. A read-only audit of `pdf-model`'s image path (`image.rs` and `image/`), of
`pdf-sandbox`'s decode dispatch and its JPEG, JBIG2 and JPEG 2000 routes, of the `pdf-syntax`
filters that produce image samples, and of `hayro-jbig2`, `hayro-jpeg2000` and `zune-jpeg` where
they size an allocation from a header. It audits main at `09b6f3d71` and was worked in the worktree
`pdf-viewer-audit`. Nothing was built or run. Each finding is evidence from reading the code, and
each names the failing test a fix round writes first.

Findings:
[`2493-image-decoders-hostile-image-audit/findings.json`](2493-image-decoders-hostile-image-audit/findings.json),
`2493-Y01` to `Y08`: 3 high, 4 medium, 1 low.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against decompression bombs and
pathological content, and it puts JBIG2 and JPEG 2000 in the sandboxed process. This review reads
the image path the way a hostile image would. It asks:

- is width x height x components x bits checked for overflow, and against a budget, before
  anything is allocated, in both processes?
- is filter output bounded per chain and per document?
- are `/Decode`, `/BitsPerComponent`, the colour space's component count and Indexed `hival`
  checked against each other?
- is a soft mask of another size resampled within a bound?
- are JBIG2's globals, symbol dictionaries and regions, and JPEG 2000's tiles, components,
  code-blocks and precincts bounded, and decoded only in the sandbox?
- is the in-place DCT decode bounded as the worker is?
- is every refused image said by name?

Reviews 2490 to 2492 supply the trap: a budget that charges only one part of what it holds. Here
it appears as a bound asked of the dictionary and spent on the codestream (Y01), and as a bound
priced in samples and spent in some other unit (Y02, Y03, Y06).

## What was read

**Read here, at the lines each finding cites:**

- `image.rs`: MAX_SAMPLES, `sandboxed_decoder`, `decode` and `decode_parts`.
- `image/dispatch.rs`: `decode_parts_in`, `soft_masked`, `samples_of` and `image_source`.
- `image/unpack.rs`: `unpack`, its three fast arms' allocations, `colour_key_masks`,
  `sample_rgba` and `resolved_sample`. `image/convert.rs`: SampleMemo.
- `image/space.rs`: `Decode`. `pdf-colour` `colour/parsing.rs`: Indexed.
  `function.rs`: MAX_INSTRUCTIONS.
- `image/soft_mask.rs`: `soft_mask_entry`, `mask_plane`, `grey_plane_of_frame`, the
  device-scale eligibility, `apply_soft_mask` and `eager_soft_mask`.
- `image/mask.rs`: `combined_grid`, `worth_combining` and the colour-key reading.
  `image/combine.rs`: `combine_on_the_finer_grid`. `image/cache.rs`: `MaskCache::read`.
- `image/dct.rs`: `jpeg_of`. `image/jbig2.rs`: whole. `image/ahead.rs`: the budget.
- `pdf-sandbox` `lib.rs`: `isolation` and `decode`. `decode.rs`: `here`, the bounds, `jbig2` and
  `address_space_for`. `jpeg.rs`: `jpeg_options`, `decode`, `within_bounds`, `worker_samples` and
  `decode_in_place`. `in_process.rs`: the module comment and MAX_ABANDONED.
- `pdf-syntax` `document/images.rs`: `image_stream_reported`. `filter.rs`: the predictor's end.
- `hayro-jbig2` `gray_scale.rs`, `hayro-jpeg2000` `tile.rs` and `codestream.rs` at the cited
  lines, and `zune-jpeg`'s `mcu_prog.rs` coefficient allocation.
- `viewer-confined` `worker.rs`: `confine`.

**Three Sonnet passes.** Their full lists are this round's scratch:

- a census of prior findings over every review's `findings.json` (109 findings);
- the `pdf-syntax` filters that produce samples: predictors, LZW, RunLength and the ASCII
  filters;
- the JBIG2 and JPEG 2000 routes, and their dependencies' bounds.

A finding that rests on a census line and was not re-read says so in its `source`.

**Not read:**

- `image/jpx.rs` and `pdf-model/src/jpeg2000.rs`, past the census;
- `image/ccitt.rs` and the sandbox's CCITT decoder (2485 audited them);
- `image/cache.rs`'s RasterCache and `image/device_scale.rs`, past the combine call;
- `pdf-sandbox`'s `jpeg/cut.rs`, `jpeg/restart.rs` and `jpeg/hostile.rs` (2313 audited them);
- `protocol.rs`, `encode.rs` and the lockdown modules;
- `inline_image.rs`.

## What holds

- **Each grid, by itself.** The dictionary's /Width x /Height is held to MAX_SAMPLES (2^28)
  before anything else is read (dispatch.rs:61-66). A JPEG frame's own grid is held to the same
  bound before any decoder is asked (dct.rs:203-210, jpeg.rs:887-904), and `zune-jpeg`'s default
  axis limit is replaced deliberately (ADR 0454). The JBIG2 page is held to 2^28 pixels in the
  worker and must equal the dictionary's (jbig2.rs:114-122). The JPEG 2000 grid steps down its
  resolution levels until 2^26 samples admit it.
- **Arithmetic.** Every row and grid product in `unpack` saturates. The filter sweep found no
  arithmetic that panics under overflow checks, and no `with_capacity` sized from a dictionary
  value.
- **Depth and ranges.**
  - `/BitsPerComponent` outside 1, 2, 4, 8 and 16 is refused by name (unpack.rs:200-205).
  - `/Decode` is tabulated and clamped to the component's range.
  - A colour-key range outside 0..2^bits-1 is refused by name (mask.rs:290-295).
  - An Indexed sample past `hival` is the table's nearest entry by construction.
- **The soft mask by dictionary.** `combined_grid` and `worth_combining` route a pair whose
  dictionary grids are past the bound to the device, or refuse it by name (soft_mask.rs:178-216).
  Y01 is the codestream half that this does not see.
- **The filters.**
  - ChainBudget charges every stage's output, the predictor included (2307-S05's fix).
  - Flate reserves at most limit + 1.
  - LZW's table stops at 4096, and /EarlyChange other than 0 or 1 is refused.
  - RunLength and ASCII85 overshoot by at most one run.
  - A predictor's row buffers are never sized from /Columns.
- **Where the codecs run.**
  - JBIG2 and JPEG 2000 are decoded only through `pdf_sandbox::decode`. The default is a worker
    under seccomp, Landlock and RLIMIT_AS, and an unknown policy byte reads as Sandboxed
    (lib.rs:170-177).
  - A missing worker is an error. It is never a fall back to this process.
  - `pdf-model` holds no codec dependency.
  - Isolation::InProcess is set by `--no-sandbox` (warned) and by processes that confine
    themselves first.
- **Every refusal is typed.** ImageError and SandboxError carry their sentences, and a shortfall
  travels with the picture. The exceptions are an allocation that aborts the decoding process
  (Y03) and a decode that never returns (Y02).

**Not re-filed:**

- 2307-S17: MAX_SAMPLES does not count components. Y05 is the other half, where a stream carrying
  nothing charges the bound in full.
- 2491-Q04: rasters are not charged to the list. Y05 says what one raster costs.
- 2491-Q10: the Indexed table.
- 2313-S06 and 2313-S08: the band raster, and the JPEG 2000 budget's channel count, palette
  Csiz included.
- 2387-Y05 and 2466-B05/B06: the DCT route's walks, protocol and worker choice. Y06 is its memory.
- 2490-N06, N07 and N14: per-document budgets, /Filter length, and CI fuzzing. Y04 and Y07 are
  the image-specific halves.
- 2142-B03/B04/B05/D01: predictor parameter readings.
- 2317-C07: the MAX_ABANDONED race.
- 2369-G01 to G05: image semantics.

## The findings, by what a hostile image buys

**Gigabytes the dictionary never states (Y01, Y05):**

- **Y01.** Two DCTDecode frames under 16 x 16 dictionaries, an image and its soft mask, skewed
  in opposite axes. The pair passes the bound on the dictionaries and is combined on the frames'
  grids, about 16 GiB, in the host.
- **Y05.** A dictionary of 60 bytes and an empty stream is a 1 GiB raster.

**Time without a budget (Y02).** A 16-bit Separation image, or a DeviceN image of five
components, runs its tint transform once per sample: up to 2^28 calls of up to 2^16
instructions each, with no deadline. A predictor makes the samples from kilobytes.

**An abort, not a refusal (Y03, Y06):**

- **Y03.** A JBIG2 halftone grid allocates 65 535^2 u32 before any check, and a JPEG 2000 SIZ
  of 1 x 1 tiles collects 2^26 tiles. Each ends the process it runs in. That is the worker
  ordinarily, the confined renderer of the whole document under `viewer-confined`, and the viewer
  under `--no-sandbox`.
- **Y06.** The in-place DCT route has no memory ceiling. A progressive CMYK frame at the pixel
  bound allocates 2 GiB of coefficients in the host, and the worker it stands in for would be
  sized at 16 GiB for it.

**Budgets that charge a part (Y04, Y07):**

- **Y04.** An image's filters run to 1 GiB whatever the image can use, though §7.3.8.2 infers
  its length, and decode-ahead charges a 1 x 1 image 4 bytes.
- **Y07.** One /JBIG2Globals is inflated and copied once per image that names it.

**The rest (Y08).** Two `Arc::from(slice)` copies double the peak of the largest rasters and
streams.

## Fix groups, in order

1. **G1-codec-grids** (Y01, then Y05). Ask the grid bound of the rasters actually built, at the
   combine, and stop allocating rows no data carries.
2. **G3-codec-allocations** (Y03, then Y06). Refuse by name before the fork allocates: the
   halftone grid, a region-pixel sum, the tile count, and a progressive frame's coefficients.
   Then size the DCT worker by the working set before A1614's switch.
3. **G2-conversion-time** (Y02). Price conversions as samples x instructions, and check a deadline
   per row.
4. **G4-image-budgets** (Y04, Y07, Y08). Pass §7.3.8.2's length into the chain, memo the globals,
   and drop the copies.

Every group's first test goes into `crates/pdf-model/tests/hostile_images.rs` or
`crates/pdf-sandbox/tests/hostile_codecs.rs`, under a counting global allocator, so the files grow
into the instrument 2490-N14 found missing.

## Questions

None. Each fix is a bound whose value a format document or a measurement supplies, and each
refusal already has a typed home.
