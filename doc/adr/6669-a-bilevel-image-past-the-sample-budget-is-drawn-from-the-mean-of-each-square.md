# 6669 — A bilevel image past the sample budget is drawn from the mean of each square of its samples

Session 2808. Status: **accepted**. Context: `doc/questions/Q2264` and the owner's `A2264`, ADR 6311,
ADR 0321, ADR 6605, ADR 5877. Clauses: ISO 32000-2 §7.4.6, §7.4.7, §8.9.5.1, §8.9.5.2, §8.9.6.2.

## The question

`pdf.js-9632-0` to `-4` are one `CCITTFaxDecode` image, 21 600 × 14 400 one-bit samples (311 040 000),
past `image::MAX_SAMPLES` (2²⁸), so the page was drawn without it. Q2264 asked whether such an image may
be drawn from a reduced decode; the owner agreed to option 1, the smallest integer reduction that fits,
said out loud, and asked beside it whether parts could be resampled on demand when the reader zooms in,
allowing a refusal "if too slow or complicated".

## The decision

**The reduction is this reader's choice, not a clause's**, and is said so beside the drawing every time.
§7.4.9 NOTE 3 licenses a lower resolution for `JPXDecode` alone; §7.4.6 and §7.4.7 state none.

- **What a reduced sample is.** §8.9.5.1 maps an image's grid onto the unit square whatever its size, so
  a grid of ⌈w ÷ k⌉ × ⌈h ÷ k⌉ covers the square the full one does. Table 87 makes these filters' samples
  one bit, and §8.9.5.2's `/Decode` maps the two values to two levels; the mean of a square with `m` ones
  of `n` samples is the point `m ÷ n` of the way between them, whatever they are. The worker counts that
  share for each k × k square as rows arrive, a byte at a time (`pdf_sandbox::decode::Reduced`), so the
  grid is never held; an edge square's share is of the samples it holds. `pdf_model::image::reduced` maps
  the share onto the line between the two answers the four-byte route itself gives for 0 and 1: greys
  (`layout::neutral_levels`) for an image, a coverage (`layout::coverage_levels`) for §8.9.6.2's mask.
  One byte a sample, never four.
- **The budget.** `k` is the smallest side whose grid fits `pdf_sandbox::REDUCED_BILEVEL_SAMPLES`, 2²⁷,
  half the worker's answer limit (2²⁸ bytes), so a reduced answer always fits one response; that is under
  `MAX_SAMPLES`, so the drawn image is inside principle 3's budget. A reduced decode is admitted up to
  `REDUCED_BILEVEL_PIXELS`, 2³⁰ source pixels (four times the ordinary bound): `CCITTFaxDecode` holds
  one line, `hayro-jbig2` the page packed (128 MiB there). The witness takes `k = 2`.
- **The request carries `k`.** `CcittParameters::reduction` and `Request::Jbig2::reduction`, 1 for the
  filter's own grid; `Bilevel::reduction` says what came back. The worker refuses a zero, a grid past
  2³⁰, or an answer past 2²⁷ by name: the pipe carries no invariants.
- **Where it applies**: an image with nothing to pair by position — no `/Mask` (§8.9.6.3's stencil is on
  the full grid; §8.9.6.4's colour key tests each one-bit sample, which a mean is not), no `/SMask` —
  whose two levels are greys or a stencil's, and whose CCITT `/Columns` is its `/Width` (a square across
  Table 11's byte padding would mix in samples that are not the image's). Anything else past the budget
  keeps its refusal, `image of N samples exceeds the limit of 268435456`.
- **A short decode** keeps the bands it delivered whole and places them in the top of the unit square
  (`Parts::stated_height`, ADR 5877); a band the stop falls in mixes data and the worker's padding.
- **Said aloud** through `Parts::shortfall`, ahead of any filter sentence: "drawn reduced: its 21600x14400
  samples are past the 268435456 one image is decoded to, so each sample drawn is the mean of a 2 x 2
  square of them, 10800x7200 in all; finer detail than that is not drawn at any zoom (ADR 6669)".

The mean is taken of the levels as the route writes them (encoded, not linear light), which is what every
backend's own downsampling of an image does.

**The reducer counts a row by its minority bit** and passes over a byte holding none of it, with a table of
each byte's pieces where the side divides a byte (2 or 4). Measured in process on the witness (release,
the machine at load 40 to 70): the decode alone 0.23–0.24 s; with the first reducer, a popcount for every
piece of every byte, 2.0 s at `k = 2`; counting the minority bit, 0.89–1.20 s; with the table, 0.64–0.78 s.

## On-demand resampling (the owner's note): measured, not built

A census of the corpus (99 809 files, 276 063 `CCITTFaxDecode` and `JBIG2Decode` images whose grid the
dictionary states) finds 44 past 2²⁸ and four past 2³⁰, which stay refused: two are 458 477 041 × 26
and one 23 893 079 × 3 300, no scan's shape. The largest under 2³⁰, `GHOSTSCRIPT-702872-0`'s image
masks of 23 796 × 34 584 (k = 3; a packed grid of 98.1 MiB), **keep their refusal**: their `/Columns` is
23 800, Table 11's byte padding, and a square across it would count samples that are not the image's.
Carrying `/Width` to the worker, so that its reducer stops there, would draw them; it is the next step.
Measured on the witness:

- **The packed grid** is 38 880 000 bytes (37.1 MiB), one bit a sample: half the 77 760 000 of the
  2 × 2 reduction drawn now, so holding it is affordable.
- **A region at the bottom costs the whole decode**: 0.23–0.24 s in process, release. T.6 codes each
  line against the one above and Table 11 states no restart point; T.88's generic region is coded from its
  first row on one arithmetic decoder. Each re-reduction of a held grid to another side costs the
  reducer's 0.4–0.5 s again.
- **The tile path has a hook and not a home.** `pdf_render::ImageAtDeviceScale` produces samples at the
  device's grid for a placement (`Grid::for_placement`), but whole: on this page at 400 % that grid is the
  full 21 600 × 14 400, past `MAX_SAMPLES` again, so the producer would need the visible region, a change
  to the trait for every backend. Beside it: a bound for the worker's packed answer, the producer's grid
  charged to `content/resident.rs`'s account, the device's texture cache keyed per production, and the
  confined window's worker, which ships marks rather than lists to the host.

**Refused, by the owner's leave in A2264**: it is neither clean (four crates, one of them another
lane's) nor fast (a quarter- to half-second production at each zoom step). The reduced grid is 300
samples an inch on the witness, which a 192-dpi display shows unchanged up to 156 %. Reopened by a
viewer that draws one image region at a time, which a trait carrying a region would give.

## Evidence

- **Tests.** `pdf-sandbox`: the reduced JBIG2 decode equals a sample-at-a-time box filter of the full one
  at sides 2, 3, 7 and 64; the reducer equals it on a pseudo-random 21 × 11 grid at sides 2 to 9 with the
  bits past the width set; the worker's bounds. `pdf-model`: a corpus CCITT scan reduced at 2, 3 and 5
  through the worker equals the box filter of its full decode; a planted 16 400² CCITT image (2²⁸ + 524 800
  samples) drawn at 8 200², one byte a sample, as a grey and as a stencil under both `/Decode`s, and said; one stopping
  at half its rows keeps 4 100 bands placed in the top half; one with a colour key keeps its refusal; one of
  64² is drawn on its own grid with nothing said; `reduction_for` and the level arithmetic.
- **Looked.** `pdf.js-9632-0` page one now shows its floor plan, black on white, where it was blank.
- **Measured.** Page one, `safedocs composited --scale 1`, `RAYON_NUM_THREADS=4`, the witness evicted from
  the page cache before each run, main's release build and this one's in ABBA order, load 39 to 71.
  Main refuses the image and composites nothing: page one in 0.06–0.07 s, the parent's `VmHWM` 21–24 MiB,
  the worker's 0–2 MiB. This build draws it: 1.06–1.33 s, the parent 157 MiB (the 74 MiB raster and
  the list), the worker 225 MiB (the answer and its copy onto the wire). Main's first run, its
  binaries cold, took 10.5 s and is left out.
