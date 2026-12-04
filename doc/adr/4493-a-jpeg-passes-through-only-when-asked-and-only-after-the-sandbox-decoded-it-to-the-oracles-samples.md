# 4493 — A JPEG passes through only when asked, and only after the sandbox decoded it to the oracle's samples

Session 2529. Status: **accepted**. The owner's `doc/questions/A1835` point 2; amends ADR 4426 point
2 by an opt-in exception; ADRs 4421 point 5, 4448, 4470, 4471.

## Context

ADR 4426 point 2 writes every image as PNG of the oracle's samples, so that no byte of the document
reaches a decoder outside this tree's confinement; a `DCTDecode` image (ISO 32000-2 §7.4.8) then
costs three to ten times its codestream. The owner answered `Q1835`: PNG stays the default, and an
opt-in passthrough forwards the codestream "only after `pdf-sandbox` has decoded/validated them once
(where colour space, `/Decode`, and masking allow)".

## Decision

1. **`print_job::xps::Options::jpeg_passthrough`**, off by default, is the option; the read-back
   example takes it as `--jpeg-passthrough`.
2. **The interpretation names the codestream.** Under `Purpose::Print`, an image drawn from a chain
   ending in `DCTDecode` is recorded as `pdf_render::ImageMark` — the samples' `Arc` the command
   shares, and the codestream after the filters before it — beside the glyph marks (ADR 4477) and
   for the same reason: identity, never an index.
3. **What qualifies** (`print_job::xps::passthrough`), each failure a named `ImageAsPng`: a mark
   exists; the writer places the image's own samples, not §10.7.4's centres (ADR 4470) or the
   oracle's reduction (ADR 4471); every sample is opaque; the markers say what ECMA-388 section
   9.1.5.1 lets the writer state — one or three components (CMYK "is NOT RECOMMENDED" [S2.7]), no
   EXIF `APP1`, ICC `APP2` or Photoshop `APP13` (each a colour space or resolution a consumer may
   read and the PDF dictionary does not speak for), a JFIF density in known units or none; and the
   frame is the image's grid.
4. **The validation is a decode and an equality.** `pdf-sandbox` decodes the codestream as a
   consumer with no dictionary would (Table 13's `/ColorTransform` left to the codestream), and the
   result must be the oracle's samples byte for byte. That one test answers for the colour space,
   §8.9.5.2's `/Decode` and a stated `/ColorTransform` together; a verdict is kept per job by the
   samples' identity.
5. **The `Viewbox` is the frame at its stated resolution** — section 9.1.5.1's precedence, EXIF then
   JFIF then 96 dpi — since section 13.4.1 states a brush's `Viewbox` in the image's own space.
6. **The reader decodes a JPEG part the same way**, through `pdf-sandbox`, so check 3's read-back
   holds the package to ADR 4448's one level; `Limits::decode_jpeg` lets a fuzzer stop at the
   markers.
7. **The arithmetic, lossless and hierarchical processes stay PNG by choice**: section 9.1.5.1
   admits all of T.81, but what a consumer's decoder implements of it is its own, and PNG of the
   same samples costs no fidelity.

## Consequences

A person who asks gets the document's JPEG bytes on the spool, already decoded once by the confined
worker to exactly what the screen drew; everyone else gets ADR 4426 unchanged. An image inside an
oracle's region is in that raster and is not counted. Sharing one JPEG part across pages is not
built: each draw writes its part, as PNG does.
