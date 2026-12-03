# 4316 — A layer past the adapter's side is refused by name

Session 2486. Status: **implemented**. Context: audit findings 2475-R08 and 2479-K10, CLAUDE.md
principle 1 (no silent error swallowing), trap 11. It cites no clause and moves no ledger row.

`QuorraWindowRenderer::layer_texture` made a texture of whatever size it was given. Past the
adapter's `max_texture_dimension_2d` (raster's `Limits::max_target_size`) that is a validation error,
which only the uncaptured handler heard; the host reads that handler after its next present and
reported it as what the device said about that present. `viewer-device`'s sharp pass asks for twice
the window, so a window wider than half the side (8 193 pixels on the RX 580) reached it whenever it
settled.

Now `layer_texture` returns `Result`: a side past the limit is `QuorraRasterError::LayerTooLarge`,
before the device is asked, and the creation itself runs inside the validation and internal error
scopes the video pass already uses, so what the device refuses within the limit is
`QuorraRasterError::LayerDevice`. The callers decide:

- a frame's pair the device will not make is a frame refused by name (`Done::refused`, with no pair),
  the window keeping the picture it has;
- the sharp pass, a retained page, the idle build and a look stay silent, for the reason each already
  gave (a picture nobody asked for), and now are silent to the device too;
- the confined host refuses its frame the same way.
