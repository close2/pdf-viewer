# Q2264 — May a bilevel image past the sample budget be drawn from a reduced decode?

Source: round 2763 (ADR 6311); ADR 0321, ADR 4485, A1715.
Status: **open** — answered when `A2264-may-a-bilevel-image-past-the-sample-budget-be-drawn-from-a-reduced-decode.md` exists beside this file.

## What was found

Five files of the Tika issue-tracker cache, `pdf.js-9632-0` to `-4`, draw nothing where poppler and
mupdf draw a page.
They are one image: `CCITTFaxDecode`, one bit a sample, `DeviceGray`, 21 600 × 14 400 samples
(311 040 000) in 731 KB. It sits on a 2592 × 1728 pt page, which puts it at 600 samples an inch.
`pdf-model` refuses it by name, "image of 311040000 samples exceeds the limit of 268435456".
Without it the page is blank, and the refusal is reported.

The limit is `image::MAX_SAMPLES`, 2²⁸. No clause states it. It is principle 3's budget: one
image's dimensions come from the file, and the list holds every raster as RGBA, so 2²⁸ samples is
one gibibyte, which is the headroom `RESIDENT_HEADROOM` keeps for one decode (ADR 4485). The
sandbox's bilevel decoders have their own bound of the same size (`MAX_PIXELS`, 2²⁸ pixels).

The standard licenses a reduced decode for one filter only. §7.4.9 NOTE 3 says of `JPXDecode`
that "an application can select and decode only the data making up a lower-resolution version",
and ADR 0321 takes that leave for a codestream past the worker's budget. §7.4.6 states no
resolution progression for `CCITTFaxDecode`, and nothing else licenses one.

## Why it needs the owner

A reduced decode would draw a page that today draws nothing. But it is this reader's choice and
not a clause's, and it no longer draws the image as its producer specified at any zoom where
the device is finer than the reduced grid. A 2 × 2 reduction gives 10 800 × 7 200 samples
(77 760 000), inside the budget, at 300 samples an inch. At 100% zoom a screen draws the page at
96 to 192 pixels an inch, so nothing visible changes there. Past about 200% on a 2× display, the
reduced image is coarser than the device. Moving the budget is not one of the options, because
the budget is principle 3's.

## Options

1. **Reduce bilevel images by the smallest integer factor that fits the budget** (recommended).
   Each reduced sample is the mean coverage of its k × k footprint, so the image becomes grey and
   loses no ink. The reduction is said out loud, the way ADR 0321's reduced JPEG 2000 level is,
   and never silently (trap 5). The decoder reduces while it decodes, row by row, so the full grid
   is never held. That is a change in the sandbox's CCITT and JBIG2 decoders and in
   `pdf-model`'s check of the budget.
2. Keep the refusal (today's behaviour). The page draws without the image and says why.
3. Hold a bilevel image packed, one bit a sample (39 MB here), and lift its budget accordingly.
   Not recommended now: the display list's one raster layout is RGBA, so this is a change to
   `pdf_render::Image` for every backend.

## What the tree does meanwhile

Refuses the image by name, as `image of 311040000 samples exceeds the limit of 268435456`, and
draws whatever else the page holds.
