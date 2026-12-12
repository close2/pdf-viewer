# 6733 — A reduced bilevel image is reduced over its own width, not the filter's padded line

Session 2816. Status: **accepted**. Context: ADR 6669 (the reduction), `doc/questions/A2264`.
Clauses: ISO 32000-2 §7.4.6 (Table 11's `/Columns`), §8.9.5.1.

## The question

ADR 6669 draws a `CCITTFaxDecode` or `JBIG2Decode` image past `MAX_SAMPLES` from the mean of each
k × k square of its samples, and kept the refusal for a CCITT image whose `/Columns` is not its
`/Width`: the worker tiled its squares over the filter's line, so a square across `/Width` would have
counted the filter's byte padding into a mean. `GHOSTSCRIPT-702872-0`'s thirteen image masks, 23 796
samples wide with `/Columns 23800`, were refused for that alone, and the page drew none of them.

## The decision

**The worker is told the image's width, and its squares stop there.** `CcittParameters::width`
carries §8.9.5.1's `/Width` beside Table 11's `/Columns`. Table 11 says the filter "shall adjust the
width of the unencoded image to the next multiple of 8" where `/Columns` is not one, and §8.9.5.1
makes the image `/Width` samples a line, so the samples past `/Width` are the filter's and belong to
no square of the image's grid. The filter still decodes `/Columns` samples a line — the runs are coded
for that line, and `pdf_model::image::ccitt` admits a `/Columns` that is `/Width` or `/Width` padded to
a byte and nothing else — and the reducer, which already counted only the bits inside the width it was
given, is given `/Width`. The grid is ⌈`/Width` ÷ k⌉ squares across, its last one holding what is left
of `/Width`, and k is chosen from `/Width` as before.

- **Read by a reduced decode only.** A packed decode still delivers the filter's whole line and
  `pdf_model` reads `/Width` samples of each, as it always has; so the field is the caller's to state,
  like `/Height`, and the worker refuses a reduced request whose width is zero or past `/Columns` by
  name ("an image N samples wide is not within lines of M"): the pipe carries no invariants.
- **The answer states the width it reduced.** `Bilevel::width` is the filter's line packed and the
  image's width reduced, so `Bilevel::grid` and `rows_bytes` hold for both, and `pdf_model` checks the
  answer against the width it asked for.
- **The answer bound counts the image's samples.** The worker charges the decode for the filter's line
  (what it decodes) and the answer for ⌈`/Width` ÷ k⌉ × ⌈`/Height` ÷ k⌉ (what it delivers).

## Evidence

- **Tests first.** `pdf-model/tests/ccitt.rs`: a corpus scan decoded through the worker with widths
  1, 3, 5 and 7 short of its line, reduced at 4, 3, 2 and 5, equals the sample-at-a-time box filter of
  its full decode cropped to that width; a width of zero or past the line is refused by name.
  `pdf-model`'s image tests: a planted 16 395 × 16 408 image with `/Columns 16400` is drawn at
  8 198 × 8 204, not 8 200, and said so. `pdf-sandbox`: the answer bound counts 32 768 of a
  32 776-column line at k = 2 as 2²⁷ and admits it, where the line would not be.
- **Looked.** `GHOSTSCRIPT-702872-0` page one draws its map — green fields, red contours, blue lines —
  from thirteen 23 796 × 34 584 image masks at k = 3 (7 932 × 11 528 each), each said: "drawn reduced:
  its 23796x34584 samples are past the 268435456 one image is decoded to, so each sample drawn is the
  mean of a 3 x 3 square of them, 7932x11528 in all; finer detail than that is not drawn at any zoom
  (ADR 6669)".
