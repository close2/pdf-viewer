# 5655 — A soft mask's combined grid is asked of the rasters it combines

Session 2681. Status: **accepted** and **built**. Context: ISO 32000-2 §7.4.8 (a JPEG's dimensions
are in its data), §11.6.5.2 and Table 143 (a soft mask's own grid, mapped onto its image's unit
square), CLAUDE.md principle 3; review 2493 finding Y01; ADRs 1218, 1279. Code:
`crates/pdf-model/src/image/soft_mask.rs` (`apply_soft_mask`, `Softened::apart`). Test: `pdf-model`
`images_suite`'s `hostile_images::a_mask_skewed_against_its_image_by_their_frames_is_not_combined`.

## Context

`soft_mask_entry` asks `combined_grid`'s ceiling (`MAX_SAMPLES` over the finer of the two grids)
with each dictionary's `/Width` and `/Height`. The two rasters it then combines are on their own
frames' grids, which a codec states: a `DCTDecode` image stated 16 × 16 over a 2^15 × 16 frame, under
a mask stated 16 × 16 over a 16 × 2^15 frame, passed at 256 samples and was combined on 2^30, a
4 GiB allocation in the host.

## Decision

`apply_soft_mask` asks `combined_grid` again with the grids the decoded image and mask are on,
before `combine_on_the_finer_grid` allocates. A pair past it is kept apart: the mask's decoded
plane goes beside the image as `Softened::apart`, and the device combines the two at its own scale,
as it does for a stencil's mask (ADR 1279) and for a dictionary pair worth deferring.

## Consequences

- No pair is combined on a grid past the ceiling, whatever the dictionaries state.
- A pair kept apart is drawn, not refused: the mask is applied at the device's grid. Nothing is
  reported, because nothing is lost; the frames' disagreement with the dictionaries is reported
  where it was before (`contradicted_frame`).
- `MaskedAtDeviceScale::samples` still combines on the finer of the base's grid and the device's,
  each bounded on its own (the base by its frame's 2^28 bound, the device grid by the renderer).
