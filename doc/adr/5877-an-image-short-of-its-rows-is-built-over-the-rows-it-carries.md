# 5877 — An image short of its rows is built over the rows it carries

Session 2709. Status: **accepted** and **built**. Context: ISO 32000-2 §7.3.8.2, §8.9.4, §8.9.5.1,
§8.9.6.3, §11.6.5.2; CLAUDE.md principle 3; review 2493 finding Y05, review 2498's R03; ADR 0343
(unpainted, not zero), ADR 5845 (the chain runs to the grid's bytes).
Code: `crates/pdf-model/src/image/unpack.rs` (`carried_rows`), `crates/pdf-model/src/image/dispatch.rs`
(`samples_of`'s codec-free arm, `decode_parts_in`, `pairs_with_a_mask`), `crates/pdf-model/src/image.rs`
(`Parts::stated_height`, `Parts::placement`, `Parts::completed`), `crates/pdf-model/src/image/mask.rs`
(`decode_reporting_frame`, `decode_stencil_reporting_frame`), `crates/pdf-model/src/content/image.rs`
(`draw_image`).
Tests: `pdf-model` `images_suite`
`hostile_images::images_whose_streams_carry_nothing_build_no_raster_of_their_grids` (twenty 16384 × 16384
images with empty streams on one page, under a 256 MiB counted child) and
`hostile_images::an_image_short_of_its_rows_paints_the_top_of_its_square` (the picture). Plants run:
building the grid's rows fails the first; dropping the placement fails the second ("row 2 is unpainted").

## Context

`unpack` reserved width × height × 4 bytes from the dictionary and wrote four zero bytes for every
sample past the data's end. ADR 0343's picture is right — what the file never carried is unpainted —
but its price was the dictionary's grid: an empty stream under `/Width 16384 /Height 16384` was a
1 GiB raster of zeros from about sixty bytes, kept by the display list.

## Decision

1. **Behind no codec the raster is the rows the data reaches into** (`carried_rows`): at least one, at
   most the dictionary's height, the last possibly partial and unpainted past its data, as before.
   Only `samples_of`'s codec-free arm does this; a codec states its own extent.
2. **The shorter picture is placed where §8.9.5.1 puts its rows.** The image's row `y` of `h` maps to
   the band from `1 − y÷h` down, so a raster of the first `r` rows is the band `[1 − r÷h, 1]` of the
   unit square. `Parts::stated_height` carries `h` where the picture holds fewer rows, and
   `Parts::placement` is the transform `[1 0 0 r÷h 0 1 − r÷h]` the interpreter applies before the CTM.
3. **Every pairing with a mask raster sees the grid it always saw.** An `/SMask` (eager or at device
   scale, with its `/Matte`) and an explicit `/Mask` are mapped onto the whole unit square by five
   routes; where one is stated (`pairs_with_a_mask`) the raster is completed to its rows, unpainted,
   before the pairing. A colour key is a test on the samples and pairs with nothing.
4. **Callers that want one raster on the unit square get the completed one**: `decode`,
   `decode_reporting_frame` and `decode_stencil_reporting_frame` (thumbnails, a stencil through a
   pattern, the image optimiser) call `Parts::completed`.

## What each caller sees

- The interpreter: a raster of `r` rows and a transform; the page draws what it drew.
- `RasterCache`: the same `Parts`, the field with it; a hit places it the same way.
- `decode`'s callers: the raster they had.
- A display list's consumers (the oracle, print, accessibility's drawn bounds): an `Image` command whose
  transform covers the carried band, so §14.8.3.3's drawn rectangle is the band rather than the square.

## Cost

A masked image still costs its grid: the saving is the unmasked image's and the stencil's, which is
the case the audit's fixture builds and `178360.pdf` is. Telling each of the five mask routes the
stated height would carry it to masked images too; that is left to a finding that measures one.
