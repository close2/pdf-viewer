# 6446 — A JPEG frame past the pixel bound has room for no restart marker

Session 2780. Status: **accepted**. Context: CLAUDE.md principle 3; ADR 3952 (the walks allocate by
the frame); review 2313 finding S02, review 2387 finding Y05; ITU-T T.81 A.2, B.2.4.4. Code:
`crates/pdf-sandbox/src/jpeg.rs` (`restart_room`). Tests: `jpeg::hostile::restart_markers_of_a_frame_past_the_pixel_bound_are_not_recorded`,
`jpeg::hostile::the_restart_room_ends_at_the_pixel_bound`.

## Context

ADR 3952 bounded the restart markers `first_scan` records by one per MCU of the frame header's grid.
The header states that grid before anything has checked it: a 65535 x 65535 `SOF0` states 8192 x
8192 MCUs, room for 67 million markers at 24 bytes each, about 1.6 GB, and `first_scan` runs before
`within_bounds` refuses the frame for passing `MAX_PIXELS`. Failing first: such a frame with 100 000
markers in its scan recorded all of them, and a 16384 x 16385 frame had room for 4 196 352.

## Decision

`restart_room` answers **zero for a grid past `MAX_PIXELS`** (2^28 pixels, the bound ADR 3952 calls
the sample budget; `decode::MAX_SAMPLES` sizes the worker's memory and refuses nothing). The decode
refuses such a frame, so a marker recorded for it is never read: its markers set
`restarts_overflow`, the walk records none, and the frame goes on whole to its refusal.

The finding's other form, `min(mcus, MAX_SAMPLES / 64)`, was not taken: it would still record up to
four million markers, 96 MiB, for a frame that is then refused.

## Consequences

- Every frame with room is one the decode admits. Its MCUs are at most `MAX_PIXELS / 64` and the
  partial MCUs along two edges, about 4.2 million, 96 MiB of markers; that is ADR 3952's bound,
  now true of every header and not only of a `DNL` frame's.
- A frame at the bound keeps its room (16384 x 16384, 2048 x 2048 MCUs), so no frame the decode
  admits loses its restart layout.
