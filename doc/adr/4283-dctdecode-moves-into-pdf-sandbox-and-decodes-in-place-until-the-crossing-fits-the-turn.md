# 4283 — `DCTDecode` moves into `pdf-sandbox`, and decodes in place until the crossing fits the turn

Session 2461. Status: **accepted**. Context: `CLAUDE.md` principles 2 and 3; `doc/questions/Q1129`
and the owner's `A1129` (option 2: "move DCTDecode (zune-jpeg) into pdf-sandbox's confined worker";
option 1's accounting "for whichever stays"); ADRs 4259 and 4260 (the inflater and the accounting);
ADRs 1433, 1481 and 1513 (the bands); ADR 3289 (the in-place budget); ADR 1969 (an A/B taken in one
hold). ISO 32000-2 §7.4.8 is the filter. Its ledger row stays `implemented`, and its paths follow
the code.

## The decision

1. **`zune-jpeg` and every line that reads a codestream move from `pdf-model` into `pdf-sandbox`**:
   `jpeg.rs` with `jpeg/{restart,cut,hostile}.rs`. That covers Table 13's ranking against Adobe's
   marker, the `DNL`, the four components left four, both band plans and the seam the `jpeg_bands`
   fuzz target reads. `pdf-model` no longer depends on `zune-jpeg`. It keeps what a dictionary
   decides: the colour key, the matte and the colour space.
2. **The worker answers `DCTDecode`.** `Request::Jpeg` carries the codestream, the stated
   `/ColorTransform` (eight bytes, or none), a raster-or-luminance flag and whether the frame is
   decoded alone. `Decoded::Jpeg` carries the grid, the two component counts and the samples. The
   wire's magic is `PDFSBX05`. The worker decodes whole, because its filter admits no thread. A frame
   past the ordinary worker's 2^26 samples, at four a pixel, goes to a worker sized to the next power
   of two, read from the frame header (and its `DNL`) before any decoder is asked.
   `tests/jpeg_decode.rs` holds that the worker's answer is the in-place answer on seven fixtures,
   that a refusal is a sentence that costs no worker, and that a 4200 × 4100 frame reaches a larger
   worker.
3. **`pdf-model` decodes in place, through `pdf_sandbox::jpeg::decode_in_place`**. This is the route
   it had before, on a kept thread under `REQUEST_TIMEOUT`, in bands, with no copy of the codestream.
   The worker's route breaks the turn bands (below), and a regression fails the gate. So `zune-jpeg`
   still runs in the document's process. Its row in `doc/stack.md` stays in that group and says why,
   under option 1's accounting. Which construction lets the crossing pay nothing is
   `doc/questions/Q1609`.
4. **`unsafe_dependencies.rs` holds a row that claims the confined worker to the lock.** A package
   named as running "in `pdf-sandbox`'s confined worker alone" must be one that `pdf-syntax` and
   `pdf-model` reach only through `pdf-sandbox`. To calibrate the check, `flate2` is planted in that
   row and is named. The converse is a claim the lock cannot make: `pdf-sandbox` may also run a codec
   in place, and `zune-jpeg` is that case.

## The readings

One clock hold. A is main at `9f8d7d48`, and B is this tree with every `DCTDecode` sent to the
worker. Both are release builds, with the binaries copied out per arm. The load was 16 to 49.

**Launch, A B B A.** Every figure was inside its band on A. On B, two counted figures fell below
their bands: the first frame's own instructions, because the decode left the process. On
`Well-Tagged-PDF-WTPDF-1.0.pdf` (a 350 × 350 JPEG and its JPEG soft mask on page one) the count
went from 41289.2 and 41292.5 thousand to 35772.2 and 35773.5. On `bug1815476.pdf` (a 4958 × 207
JPEG beside CCITT stencils, so its worker had already started) it went from 63780.7 and 63780.6 to
46435.1 and 46434.4. The first page, in ms (A1, B2, B3, A4): WTPDF 110.8, 101.4, 108.9, 123.5;
bug1815476 126.8, 109.4, 288.6, 104.1. The other four documents carry no JPEG: AN001 100.3, 91.2,
98.5, 106.9; ISO 134.1, 87.1, 135.3, 102.9; xfa 129.8, 80.1, 86.2, 98.4; opt_demo 90.1, 90.1, 140.2,
156.6. At this load the clocks separate nothing.

**Turn, A then B**, every row that decodes a JPEG, turn and seventh turn in ms:

| page | band (turn) | A | B |
|---|---|---|---|
| `issue12841_reduced.pdf` p1, 5280 × 3792 with restart intervals | 78.10 .. 152.40 | 100.92, 99.14 | 450.83, 449.99 |
| `22060_A1_01_Plans.pdf` p1, four photographs and four JPEG masks | 105.60 .. 216.30 | 152.11, 148.75 | 636.01, 633.63 |
| `issue13931.pdf` p1 | 57.40 .. 125.00 | 100.61, 100.38 | 222.48, 225.13 |
| `issue14415.pdf` p1 | 26.10 .. 41.00 | 36.04, 35.87 | 54.14, 47.72 |

Main's own run left one row outside, `ContentStreamNoCycleType3insideType3.pdf`'s step at 1120.5
ms. That row has no JPEG, and the cause was load. Every JPEG row was outside on B by 1.3 to 4.5
times. Three costs add up: the frame decoded whole on one core, the images of a page queued
through one worker, and the raster sent through a pipe and copied again on arrival.

## What is not done

The crossing that pays nothing: threads in the decoder worker, the raster in shared memory, or
several workers. This is `doc/questions/Q1609`'s, with its recommendation. When it lands,
`pdf-model`'s one call changes to `pdf_sandbox::decode`, and `zune-jpeg`'s row moves to the confined
group, where the sweep holds it.
