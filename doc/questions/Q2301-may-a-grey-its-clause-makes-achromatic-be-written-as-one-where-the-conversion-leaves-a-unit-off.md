# Q2301 — May a grey its clause makes achromatic be written as one where this reader's conversion leaves a level a unit off?

Source: round 2800; ADR 6605, whose table check refuses such a space; ADR 6349 step 2, which listed `CalGray`
and a one-component `ICCBased` space among the colours neutral by construction.
Status: **open** — answered when `A2301-may-a-grey-its-clause-makes-achromatic-be-written-as-one-where-the-conversion-leaves-a-unit-off.md` exists beside this file.

## What was found

ADR 6605 writes an image one byte a sample only where the four bytes the four-byte route computes for every
level are a grey (`layout::neutral_levels`, `crates/pdf-model/src/image/layout.rs`), so the two layouts are
twins by construction. Two families ADR 6349 counted as neutral fail that check at a few levels, each by one
unit in one channel, with the levels either side grey:

- **`CalGray`** (§8.6.5.2): "the A component shall be first decoded by the gamma function, and the result
  shall be multiplied by the components of the white point", so its colour is the white point scaled. Under
  a D65 white and gamma 2.2 this reader's conversion answers levels 51, 170, 171, 238 and 239 a unit off
  (51 → [48, 48, 47]); under a D50 white and gamma 1.0, twelve levels
  (`cal_grey_is_written_one_byte_exactly_where_its_levels_answer_grey`).
- **A one-component `ICCBased` profile.** `PDFBOX-1350-0`, which ADR 6349 called `DeviceGray` throughout,
  states `/DefaultGray [/ICCBased 71 0 R]` in page one's resources, so by §8.6.5.6 all 45 of the page's
  images (2445 × 4724, eight bits, `FlateDecode`, `/DeviceGray`, no mask, no `/Decode`) are drawn through
  that profile. It is Adobe's "Dot Gain 20%": 912 bytes, class `prtr`, space `GRAY`, connection space XYZ,
  tags `cprt`, `desc`, `wtpt` (D50), `bkpt` and a 256-entry `kTRC` curve, and no LUT. That is ICC.1:2022
  Annex F.2's model, in which the curve's value multiplies the connection space's white point, so the
  colour is achromatic by the profile's own construction. Seven of its 256 levels come back a unit off:
  37 → [53, 53, 52], 49 → [68, 68, 67], 87 → [110, 110, 109], 106 → [129, 128, 128], 195 → [208, 208, 207],
  206 → [217, 217, 216], 226 → [233, 232, 232]. Page one's 519 758 100 samples use all 256 levels, and
  8 374 of them are at one of the seven. The probe decoded a 256-level `DeviceGray` row under the page's
  resources and under none (`Rgba` and `Grey`); its source is `~/scratch/agent/r2800/probe-grey/`.

So that page stays four bytes a sample: 2 079 032 400 bytes of raster where one byte would be 519 758 100,
and its high-water stays near 2.1 GiB (ADR 6605). Meanwhile the tree keeps today's pixels: the table check
refuses, the image is written in four bytes, and nothing is built on this question.

## Why it needs the owner

One byte states one value for three channels, and today's pixels at those levels have two. Either the
conversion changes at those levels, and every page that draws one moves by a unit, `raster_golden` among
them; or today's pixels are kept, and either the memory stays or a new layout carries them.

## The question

1. **Keep today's verdict.** The table check stands; a space with one off level stays four bytes. Cost:
   nothing in code or pixels; `PDFBOX-1350-0`'s page one keeps 2 079 032 400 bytes of raster, and so does
   every eight-bit `CalGray` image under the whites and gammas above.
2. **A grey its clause makes achromatic answers a grey.** For §8.6.5.2's `CalGray` and a one-component
   profile on Annex F.2's model (a gray curve and no `AToB` tag), converted into the device's RGB, each
   level's answer is written to all three channels as one value: the median of the three computed today,
   which at every off level found is the value two channels agree on. It applies in every route and to
   fill colours alike, so the one-byte and four-byte rasters stay twins and a fill matches an image of the
   same level. Pixels: at each off level one channel moves by one unit; on that page 8 374 of 519 758 100
   samples (0.0016 %). Every `raster_golden` and corpus page that draws such a level is re-blessed after it
   is looked at (trap 1). Bytes: page one's raster falls to 519 758 100, about 1.45 GiB less. Code: the
   conversion's one-component arm and its tests; ADR 6605's predicates stay as they are. A LUT profile of
   one component, and a group's own blending space, keep the table check, because there a tint is the
   profile's to state.
3. **One byte a sample through a table of levels.** A fourth layout holds each sample's byte and, beside
   the raster, the 256 four-byte answers, which every reader expands through. Pixels: none move. Bytes: as
   in 2, plus a kilobyte an image, and it would also take any one-component image of eight bits or fewer,
   an `Indexed` palette of colours or a `Separation` tint, to one byte. Code: every reader ADR 6349 step 3
   taught learns a layout again (render-cpu's sample fetch and area average, quorra's texture, vello's
   upload, print-job, the confined protocol's layout byte), each with an equality test: the size of the
   round that taught them.

Suggested answer: 2. Both clauses make these colours greys, and the departure is a rounding's size: one
unit in one channel at levels whose neighbours are grey. Writing the grey moves those samples to a colour
the standard states rather than away from one, at the cost of one channel's unit on 0.0016 % of the
witness's samples. Option 3 keeps today's pixels exactly but spends a layout on every reader to hold a
rounding; its wider reach (colour palettes at one byte) is a lever of its own, to be priced by the census
first rather than adopted to settle this.
