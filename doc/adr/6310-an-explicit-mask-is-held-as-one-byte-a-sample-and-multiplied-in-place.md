# 6310 — An explicit mask is held as one byte a sample, and multiplied in place

Session 2763. Status: **accepted**. Context: ADR 1433, ADR 1469, ADR 4485, A1715. Clauses:
ISO 32000-2 §8.9.6.2 and §8.9.6.3.

## What was found

`GHOSTSCRIPT-696257-0.pdf` masks a photograph of 112 716 800 samples with an `/ImageMask` stencil
on the same grid, as §8.9.6.3 permits. It completed at a 2177 MiB peak, which matches five rasters
of 450 MB alive at once when the combination is copied into its `Arc`:

1. `dispatch::decode_parts_in` copied its decoded samples into the image's `Arc` with
   `Arc::from(rgba.as_slice())`. The `Vec` behind the copy lived until the function returned, so
   every image was held twice while its masks were read.
2. The stencil went through the ordinary image route to an RGBA raster, which is the whole reason
   that route was chosen: `issue4379.pdf`'s stencil is `CCITTFaxDecode`d.
3. `combine_on_the_finer_grid` built a third raster, its `Vec` and then its `Arc`, beside the
   other three.

## The decision

- **The decoded samples are moved into the `Arc`** (`Arc::from(rgba)`), so the `Vec` is freed at
  the copy instead of at the function's end. The copy itself still holds two rasters for a
  moment, because an `Arc<[u8]>` cannot adopt a `Vec`'s allocation.
- **The stencil is held as one byte a sample.** What marks is 255 and what does not is 0. The RGBA
  raster it decoded to is dropped before anything is combined.
- **On the image's own grid, the stencil is multiplied into the image's alpha where it lies**
  (`combine::opacity_multiplied_in_place`, ADR 1469). This happens only where nothing else holds
  the raster. On any other grid, `combine_on_the_finer_grid` reads the one-byte plane at stride 1.

The arithmetic is unchanged. A stencil's opacity is all or nothing, and the alpha is
(own × {0, 255} + 127) / 255 on either route, which is the alpha itself or 0. §8.9.6.3's sense is
unchanged too: "Unmasked areas shall be painted with the corresponding portions of the base image;
masked areas shall not be."

## Evidence

`image::mask::tests::a_stencil_on_the_images_grid_is_applied_in_the_images_own_raster` decodes a
stencil three ways: on the image's 8 × 5 grid, on a finer 16 × 10 grid, and on a coarser 4 × 5
grid. Each result is compared whole with the earlier construction, which the test keeps as its
reference: the decoded raster, read all or nothing, combined over a third raster. The test also
asks whether the answer *is* the image's own raster, which must hold exactly where the grids are
one. It failed first with the in-place branch skipped (`8 × 5`: `left: false, right: true`), and
it passes with the branch in place.

Measured with this worktree's release code at four threads, peak resident set, against main:

| document | before | after |
|---|---|---|
| `GHOSTSCRIPT-696257-0` | 5.7 s, 2177 MiB | 2.7 s, 1330 MiB |
| `1161228`, `PDFBOX-1350-0`, `GHOSTSCRIPT-692489-0` | 2505, 2103, 1998 MiB | 2499, 2116, 1987 MiB |
| `GHOSTSCRIPT-691418-0`, `GHOSTSCRIPT-698711-0` | refused by name, `ResidentBytes` | the same |

The other five do not move, because their peak is the display list's resident rasters (ADR 6311)
and not one decode's transient. `GHOSTSCRIPT-696257-0`'s 1330 MiB matches three rasters: the
image, and the stencil's samples being copied into their `Arc`. The after-build was a line-table
release build, the same code generation with line tables added. Wall times are single runs on a
shared machine, so the claim is the peak.

## What it does not change

The momentary peak of an image and its stencil on one grid is still three rasters, while the
stencil's own samples are copied into their `Arc`. A stencil decoded straight to a plane would
remove one of them. That needs a private route for the stencil, which the ordinary route was
chosen to avoid, so it is not taken here.
