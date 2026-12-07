# 4965 — An affine transfer over every mark and no paper is each colour mapped

Session 2595. Status: **accepted**. Builds ADR 4897 decision 2, narrowed; ADRs 0570, 1125, 3806,
4426. ISO 32000-2 §10.5, §11.7.5.2, §11.7.5.3.

## Context

ADR 4897 proposed one affine map per channel, "in force for every mark and the page's default
alike", after a census. The census (100 376 files of the six corpora on this machine — the corpus
cache's three, GWG, the print and the PDF/UA samples — 41 038 opened past a `/TR`-or-`/ObjStm` byte
filter, 301 unreadable):
each `/TR`/`/TR2` was evaluated at the 256 inputs `i/255` and classed identity where every value
lies within half a level of `x`, affine where every value lies within half a level of the line
through `T(0)` and `T(1)`, other otherwise. ExtGState transfers: identity 25 941 (19 123 of them
`/Default`) in 2 934 files, other 62 in 21 (all sampled), affine 20 in 8 files: the negative
`1 − x` in six (PDFBOX-3221-0 and pdf.js-LINK-6931-0 one document), `0.5x + 0.5` and `{pop 1}`.
Soft masks' `/TR`, Table 144's and not §10.5's: 3 820 affine (all but one the negative) in 143
files, 45 identity. The 177 "unevaluable" were `/TR` as a role-map tag, trap and job-ticket keys.

A second pass read each affine transfer's page. Only GHOSTSCRIPT-696008-0's page holds every mark
under it, opaque, over a first fill of the whole page; the rest mix it with the identity (images
only, PDFBOX-3221, GHOSTSCRIPT-687803), paint under `/Multiply` (695919) or leave paper (696534).

## Decision

1. **The page's default is the identity** (`pdf_render::transfer_channel`: no run, no function), so
   ADR 4897's condition cannot hold for a map that is not. What is exact: a pixel is
   `Σ wᵢ·cᵢ + w₀·paper`, the oracle prints `T` of it, a rewritten package `Σ wᵢ·T(cᵢ) + w₀·paper`,
   and these agree for an affine `T` when every mark is under `T`, every mark is a solid colour of
   alpha 1 under `Normal` with no mask (so no pixel falls to the default), and
   `w₀·T(paper) = w₀·paper`: `T` keeps white, or the page fills whole job pixels and its first mark
   is an opaque fill of a rectangle holding the raster.
2. **Built for those pages** (`classify::affine_transfer`): the writer takes each solid colour
   through `T`, read from the oracle's own byte tables; a mark stated in an ICC profile is written
   as the mapped sRGB, since a `ContextColor` carries the unmapped one. The bound: the table entries
   lie within half a level of the line and the written colour rounds once more, under check 3's.
3. **Every other transfer stays the page** (`TransferFunction`): shadings, images, groups and
   masks are not rewritten here, and a page ending inside a pixel leaves paper the map takes.

## Consequences

`stated_constructions.rs` (failed first): the inverted page reads black, cyan and white and back
within the level; over paper, and on a page ending mid-pixel, the page stays one raster.
