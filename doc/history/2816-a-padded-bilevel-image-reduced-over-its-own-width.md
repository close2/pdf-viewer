# 2816 — A padded bilevel image reduced over its own width, and a masked one refused by name

Lane 3, `round-2816` (`main` after 2808). ADRs 6733, 6734.

**Padded rows (ADR 6733).** `CcittParameters::width` carries §8.9.5.1's `/Width` beside Table 11's
`/Columns`; a reduced decode's squares stop there, so no mean takes in the filter's byte padding, and
its answer states that width. A packed decode is unchanged. The worker refuses a reduced width of zero or
past `/Columns` by name, and charges its answer bound to the image's samples, not the padded line.
`GHOSTSCRIPT-702872-0`'s thirteen 23 796 × 34 584 image masks (`/Columns 23800`) now draw at k = 3,
7 932 × 11 528 each, said through `Parts::shortfall`: its map's fields, contours and roads (looked).

**Tests first.** A corpus scan reduced through the worker at widths 1–7 short of its line equals the
box filter of its full decode cropped to that width (k = 2, 3, 4, 5); a width of none or past the line is
refused; a planted 16 395 × 16 408 image with `/Columns 16400` draws at 8 198 × 8 204; the answer bound
admits 32 768 of a 32 776-column line at k = 2. Each failed or did not compile on `main`.

**Masks (ADR 6734).** Not built: a mean under a mask is Σαᵢcᵢ ÷ Σαᵢ at opacity Σαᵢ ÷ n, which needs each
square's pairs of bits from both streams in one pass, a paired worker request; the ADR lists its four
steps. The refusal now says why: `ImageError::TooLarge::not_reduced` names a stencil `/Mask` (§8.9.6.3),
an `/SMask` (§11.6.5.2), a colour key (§8.9.6.4), an unapplied `/Mask`, a filter, levels, or the 2³⁰ room.
**Census** (2808's, re-run reading `/Columns`, `/Mask`, `/SMask`; 99 809 files): the same 44 images past
2²⁸, four past 2³⁰; none carries a `/Mask` or `/SMask`, so the joint reduction has no corpus witness. Only
`GHOSTSCRIPT-702872-0`'s thirteen state a `/Columns` other than `/Width`: those thirteen now draw.
**Ledger.** 7.4.6, 8.9.6.3, 11.6.5.2 implemented → implemented (tests added). No other row moved.

**Numbers** (`safedocs composited --scale 1`, gates profile, main and this build ABBA, file evicted,
`VmHWM` polled, load 21–35). `pdf.js-9632-0`, 16 runs each: main 1.07–3.27 s, this build 1.07–3.18 s
(last twelve's medians 1.36 and 1.28 s), parent 158–159 MiB, worker 226 MiB in both: 2808's hold.
`GHOSTSCRIPT-702872-0`: main 14.9–15.7 s, parent 193 MiB, nothing drawn (it decoded the thirteen at k = 3
and refused them after); this build 15.7–20.4 s, parent 1240 MiB, worker 266 MiB in both: the thirteen
91 MiB coverages held at once, new work inside ADR 6311's 3 GiB resident account.

**Gates.** `final.sh`, one stamp start to end, 38 packages (`pdf-sandbox` and its reverse dependencies):
fmt 0, clippy 0, bins 0, Windows lint 0, nextest 0 (9428 run, 9428 passed; `audit-diff` 0 of an empty
manifest), doc 0, conformance 100, fuzz 0, `corpus` 0, `raster_golden` 0, `drawn_while_read` 0.
Conformance's two: this record's Gates paragraph (written after) and `how-a-page-lands-on-the-screen.md`
Stage 1, which reads `image.rs`: re-read whole, nothing false, stamped. Then conformance 0 (540 of 540).

**Left, in order.** (1) The paired reduction under a `/Mask` or one-bit `/SMask`, ADR 6734's four steps.
(2) A region-carrying `ImageAtDeviceScale`, if the owner wants zoomed detail (ADR 6669).
