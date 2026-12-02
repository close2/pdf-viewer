# 2482 — The instruments and the sound crate audited

This is a read-only audit of main at `f39da5848`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The subject is five crates, read as a round that must trust their verdicts would:

- `gate-ratchet`: does a ratchet only tighten, can it be loosened silently, does it fail on a
  missing input?
- `raster-compare`: is its metric the one ADRs 0243 and 0771 describe, and can two different
  rasters compare equal?
- `test-scenes`: does each expected value come from a clause rather than another renderer?
- `quorra-draw`: what does it draw with, and does it hold the GPU lock?
- `quorra-sound`: is audio decoded only in the confined worker, is every buffer bounded, and do the
  tests use a stand-in device?

Findings already filed and not filed again:

- 2346-Q09: a ratchet's bound is never compared with the parent commit's.
- 2338-V07: `JUST_NOTICEABLE = 4` is argued only by impression.
- 2314-T10: `basic_pdf` is judged by agreement with three references.
- 2389-S01 to S07: the sound length bound, the helper's life and death, `/Mix`, the unconfined
  helper.
- 2364-D05 and D12: release builds and the in-process decoders.
- 2479's viewer-device "skipped: no adapter" finding. Its quorra-draw instance (I02) is new.

## Findings

Nine findings: 0 high, 2 medium, 7 low. The details are in `2482-instruments-and-sound-audit/findings.json`.

- **I01 (medium).** `quorra-draw` keeps only the display list. It drops `Interpretation::unsupported`,
  so a page drawn incompletely is written with exit 0 and no word on stderr. `quorra-transform
  render`, whose device half it claims to be, reports each such entry as a warning.
- **I02 (medium).** `quorra-draw`'s one end-to-end test returns green when no graphics device comes
  up. A regression in headless bring-up passes, against ADR 0004.
- **I03 (low).** The test that runs the real sound helper passes whether the device opens or not. It
  also opens whatever default output the machine has, never a named stand-in.
- **I04 (low).** SSIM is computed on luminance times alpha, which is the pixel composited onto black.
  A black mark on a transparent raster is therefore structurally identical to nothing, and the comment
  says the opposite. This is latent while every page raster is opaque.
- **I05 (low).** `compare_with_tile` does not check `data.len()`: a short raster panics instead of
  returning an error. A missing similarity entry counts as 1.0, the passing value.
- **I06 (low).** `sampled_colour_at`'s stated interpolation error is twice the true bound (0.044
  where the closed form gives 0.022) and is placed at the inflections, where it is zero. The
  render-cpu test still catches the old grid: a model puts 15 of its 20 points over the tolerance.
  But no test plants that grid back.
- **I07 (low).** The two headroom entry points accept an empty reason. They have no caller today.
- **I08 (low).** `shading_background`'s quadrant labels assume y runs downward on a y-up page. A
  render-gpu probe's comment names the wrong quadrant. The assertions hold.
- **I09 (low).** The four-component expected pixels rest on the chosen CMYK table (ADR 0484), and the
  test comments do not say so. One conversion expectation comes from the code under test.

## What holds

**`gate-ratchet`.** Every entry point prints before it asserts. `ceiling` and `floor` allow zero
slack, so a population of zero from a missing input fails any non-zero bound. The three ceiling
callers (`dates.rs`, `corpus.rs`, `xmp.rs`) are each paired with a floor or named populations, which
fail on an empty walk. `population` names both directions of a swap. `band` prints only, which is
deliberate, and its three callers judge with `contains`, which fails on NaN.

**`raster-compare`.** It checks dimensions before format, and every caller that swallows an `Err`
(`oracle.rs`, `pages_corpus.rs`, `render-raster`'s corpus) has compared the sizes first. The metrics
are the four the oracle ADRs name: mean, worst tile, differing fraction and SSIM. The thresholds live
in the gates, not here.

**`test-scenes`.** No expected value of a scene pixel comes from another renderer or from our own
output, except `pdfref`'s consensus harness, which is that by design. A Sonnet census checked the
arithmetic of the knockout, cone, Hue, sRGB and wash values, and they are correct.

**`quorra-draw`.** It draws on `render-raster`. The lock hook is installed before the device exists
and released, with the device, before the PNG is encoded. The pixel budget is checked before
allocation.

**`quorra-sound`.** Every sound reaches the player through `pdf-media-worker` (samples, WAVE and
MP4), and no host crate calls a decoder in process. The worker sends `i32` samples, so amplitude is
bounded upstream. The helper's wire bounds a run at 2^24 samples and text at 4,096 bytes before
allocating. The window rejects a zero device format (`convert.rs:184`). Every reply wait is
`ANSWER_WITHIN`, and a closing helper is killed after `EXIT_WITHIN`. The measured-in-use instrument
uses the `file` plugin or `snd-aloop`, and is `#[ignore]` outside `tools/audio-in-use.sh`.

## Read, and not read

**Read whole:** `gate-ratchet/src/lib.rs` (1-475), `raster-compare/src/lib.rs` (1-330, and its test
names) and `ssim.rs` (1-380), `quorra-draw` (`main.rs` 1-281, `tests/draws.rs` 1-152), and
`quorra-sound`'s `lib.rs`, `helper.rs`, `held.rs`, `client.rs` (100-430) and the binary (1-426).

**Read in part:** `quorra-sound`'s `wire.rs` (bounds and reply reading) and `tests/pipe.rs` (header,
305-368). From `test-scenes/src/lib.rs`: 1-96, 140-240, 505-560 and 1440-1800, plus every doc line
of 240-1440 searched for numeric claims. Also read were the callers named above, ADR 0004, and the
openings of ADRs 0243 and 0771.

**Read by a Sonnet subagent, not by me:** the 23 users of `test-scenes` and their asserted values.
Its flags were re-checked here before filing (I08, I09). One flag was not filed: a counterfactual
"64 of 255" in a `headless_quorra.rs` comment, which is plausible and outside the scenes.

**Not read:** `ocr.rs` and `type4.rs` beyond their citations, `test-scenes`' `lib.rs` 1800-2084
(`unaligned_full_bleed`, `basic_pdf`), and the external portable suite's `quorra-gpu` adapter.

## Fix groups, in order

1. **instrument-loudness**: I01.
2. **device-tests-fail-not-skip**: I02, together with 2479's viewer-device instances.
3. **raster-compare-fail-closed**: I05, then I04.
4. **sound-helper-tests**: I03.
5. **scene-derivations**: I06 (plant the grid first), I08, I09.
6. **ratchet-headroom**: I07.
