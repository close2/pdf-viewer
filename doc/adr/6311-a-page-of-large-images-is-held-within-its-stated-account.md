# 6311 — A page of large images is held within its stated account

Session 2763. Status: **accepted**. Context: ADR 0321, ADR 4485, ADR 4486, A1715 (with A1745),
ADR 6310; Q2264. Clauses: ISO 32000-2 §7.4.6, §7.4.9 and §8.9.5.

## The question

Round 2755's survey listed six documents that finish at 2.0 to 3.5 GiB, or are refused. It asked
three things of them: what is held at once that need not be, whether a budget principle 3 states
should have refused them, and whether a reduced decode answers `pdf.js-9632-*`, which draws
nothing.

## What is held, and the account that bounds it

The display list holds each distinct raster once, as RGBA at its source resolution, until the page
is drawn. `content/resident.rs` charges each raster once, by `Arc` identity, to the
interpretation's one account (A1715, ADR 4486). The account's total is `RESIDENT_BYTES`: the
worker's 4 GiB ceiling less `RESIDENT_HEADROOM`'s 1 GiB, so three gibibytes.

- `GHOSTSCRIPT-691418-0` and `GHOSTSCRIPT-698711-0` pass it, with rasters of 3 220 894 304 and
  3 222 344 944 bytes. Both are refused by name, as `ResidentBytes`. The account did what it states.
- The other four are inside it. `1161228` holds 56 ICC RGB JPEG images, 558 M samples, which is
  2.23 GB as RGBA. `PDFBOX-1350-0` holds 45 one-component ICC images, 520 M samples, which is
  2.08 GB. The survey's 1.9 GiB was its own limit, not the program's, so no budget is moved.

## What was held that need not be

- One decode's transients, on an image with an explicit mask: ADR 6310 (`GHOSTSCRIPT-696257-0`,
  2177 to 1330 MiB).
- A one-component image held at four bytes a sample. `PDFBOX-1350-0`'s 520 MB of grey is held as
  2.08 GB, because RGBA is the list's one raster layout. Changing that is a change to
  `pdf_render::Image` for every backend. It is the next lever on these pages, and it is not taken
  here.

## A premise of the headroom that does not hold by itself

`RESIDENT_HEADROOM` keeps room for the largest raster one decode makes before it is charged, one
gibibyte, and it bounds the filter chain's transient separately. But an
`Arc<[u8]>` cannot adopt a `Vec`'s allocation. So a decode holds its raster twice at the moment it
copies it into the list's `Arc`, and an image with a stencil on its grid holds three (ADR 6310).
At `MAX_SAMPLES`, that is two or three gibibytes beside the account, past the one the headroom
keeps. A page near the account's total, drawing an image near the sample limit, can therefore
still meet the worker's ceiling before the account refuses it by name. That is `resident.rs`'s
question and the next round's. It is recorded here because the arithmetic is this round's.

## An image past the sample budget

`pdf.js-9632-0` to `-4` are one image: CCITT, one bit a sample, 21 600 × 14 400 samples on a
600-samples-an-inch page. It passes `MAX_SAMPLES`, 2²⁸, and is refused by name, so the page is
blank. The limit is principle 3's, and no clause states it. A reduced decode is licensed for one
filter only: §7.4.9 NOTE 3's "lower-resolution version" of a JPEG 2000 codestream (ADR 0321).
§7.4.6 states no resolution progression for CCITT. A 2 × 2 reduction would fit the budget at
300 samples an inch, but it would be this reader's choice, not a clause's. It is asked as Q2264,
which recommends a mean reduction said out loud. Until the answer, the refusal stands.
