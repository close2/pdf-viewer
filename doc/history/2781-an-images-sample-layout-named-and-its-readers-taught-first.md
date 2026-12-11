# 2781 — An image's sample layout named, and its readers taught before any writer uses it

Lane 3, `round-2781` (`main` after 2776). ADR 6349's steps 2 and 3, without the GPU's readers.

**Item 1 (ADR 6453).** `pdf_render::SampleLayout` (`Rgba`, `Grey`, `Coverage { paint }`) is
`Image::layout`, and `raster_scene::SampleLayout` is `ImageSpec::layout`. Every producer writes
`Rgba` (a script after each constant `sample_alpha`, 63 literals, and in each `ImageSpec` literal;
four copies and two patterns by hand). What a one-byte sample stands for is stated once
(`grey_sample`, `coverage_sample`): a zero coverage is transparent black, the bytes
`unpack::sample_rgba` writes where a stencil does not paint. `is_consistent`, `is_opaque` and the
new `rgba_samples` read the layout. The area average reads each sample as its four bytes and writes
`Rgba`, since where a block's alpha rounds to zero a coverage reduced is no coverage of its paint;
a grey band is summed in one lane rather than four.

**Item 2.** render-cpu: the premultiplied pixmap, §10.7.4's centres (a one-byte grid sampled in its
own bytes), the memo's key with the layout. print-job's XPS path: `encode_image` (grey PNG; coverage
as RGBA), the PNG reader reads grey, the part keys take the layout, `classify` keeps grey under
three equal tables, the passthrough compares `rgba_samples`. viewer-confined: a layout tag on the
display list's wire (a coverage's paint after it), held by `is_consistent`; the thumbnail panel
crosses as four bytes.

**Pixel proof.** Each reader has a test drawing a one-byte image beside its twin: render-cpu
`all::one_byte_images` (bilinear, centres, area average, a turned grid, a coverage under two
paints), pdf-render `sample_layouts`, print-job `image` and `read_back::one_byte_images_…`,
viewer-confined frames and display list. Planted back, a layout-blind memo key and a layout-blind
XPS part key each fail their test. `raster_golden` regenerated for the field: of 974 pages, 0 raster
and 0 report digests moved, 230 list digests did (an image's `Debug` prints `layout: Rgba`). Looked
at page 1 of `images_1bit_grayscale.pdf` (one-bit grey under every filter, three stencils in their
colours) and `bug1669099.pdf` on the CPU lane.

**Walks.** Page walk "The whole walk", stages 3, 5, 7 re-read whole, none false; stamped. No ledger
row moved; no audit file edited.

**Gates.** `final.sh`, 14 crates: fmt 0, clippy 0, bins 0, Windows lint 0, nextest 0 (8374 passed,
68 skipped; `audit-diff` 0 of an empty manifest), doc 0, conformance 0, fuzz 0, `corpus` 0,
`raster_golden` 0, `drawn_while_read` 0. Its two stamps differ by this record alone.

**Left, in order.** (1) The GPU's readers: render-raster maps the layout into `ImageSpec` and keys
`caches.image` with it, raster-gpu reads `Grey` as `R8`, render-gpu expands at upload. (2) pdf-model's
`thumbnail.rs`, `image/{cache,ahead,combine}.rs`. (3) Then the writers, on `PDFBOX-1350-0`. (4) Step 4.
