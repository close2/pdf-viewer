# 3952 — The DCT glue's walks allocate by the frame, and the cut stops with its data

Session 2330. Status: **accepted**. Context: ADRs 1457, 1481, 1495; review 2313 findings S02,
S06, S07; ITU-T T.81 B.2.4.4, F.1.2.3, A.2.

## The decision

- **S02.** `first_scan` records restart markers only. A stuffed `FF 00` is a byte of data
  (F.1.2.3). The cut removes the stuffing in the one copy it makes (`cut::unstuffed`), and the
  walk keeps only a flag for stuffing after fill bytes, which the cut declines. Restart markers
  are recorded up to one per MCU of the frame. Past that, `restarts_overflow` is set, nothing more
  is recorded, and the restart layout is declined, so the frame decodes whole.
- **S07.** The cut's entropy pass stops at the first MCU row that ends past the entropy-coded
  data. The reader's position only grows, so this is the refusal the final `end <= carried` test
  made, reached one row after the data ran out instead of one frame after.
- **S06 does not reproduce.** A codestream with two `SOF0` segments (1 x 1, then 65535 x 65535)
  does not make the band layout and `zune-jpeg` read different grids. `zune-jpeg` refuses a
  second start-of-frame marker at its header, and both public routes read that header first, so
  nothing was changed. The input is kept as a test.

## The bounds and where their numbers come from

The walk had recorded 24 bytes for every two bytes of input, which is twelve times a stream the
1 GiB stream bound admits. That happened before `MAX_SAMPLES` read the grid. Now it records at
most one marker per MCU. An MCU is never smaller than one 8 x 8 block (A.2), and an interval is
at least one MCU (B.2.4.4's `Ri`), so the room is `ceil(X/8) x ceil(Y/8)`. A `Y` of zero (a
`DNL` frame) is read as `MAX_SAMPLES / X` lines. At `MAX_SAMPLES` = 2^28 that is at most 2^22
markers, 96 MiB, about a tenth of the 1 GiB raster the same grid is allowed. The cut's pass now
reads at most one MCU row's bits past its data. It had read the frame's whole grid.

## The cost

A frame with more restart markers than MCUs is decoded whole instead of in bands, and such a
frame was never a conforming one. The cut finds the stuffing by one test per byte in the copy it
already makes.

The tests are in `crates/pdf-model/src/image/dct/hostile.rs`.
