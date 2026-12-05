# 4561 — A `DCTDecode` raster is decoded into the region, and the parent's one copy stays

Session 2541. Status: **accepted**, built. Context: the owner's `doc/questions/A1727`; ADRs 4304
(the region), 4502 (the crossing measured by stage), 4503 (the kept region) and 4504 (the A/B that
named this as the next removal).

## Context

ADR 4502 left two copies in a frame's crossing. The worker decoded into a vector of its own and
copied it into the kept region, 32 ms for `issue12841_reduced.pdf`'s 80 MB frame. The parent then
copied the region out into a fresh vector, 36 ms. A1727 names the remedy for both: decode into the
region, and hand the mapped region to the image without a copy where its lifetime allows.

## Decision

1. **The worker maps the region before it decodes**, and a frame the decoder is asked for as RGBA
   directly (one or three components, read as `Luma` or `YCbCr`) is written there
   (`jpeg::Destination::Given`). In bands, each band's kept lines go to their rows of the region
   (`restart::decode_bands`); whole, `zune-jpeg`'s `decode_into` writes what its `decode` would
   have returned. The answer says the bulk is in the region (`protocol::encode_written`), and no
   byte is copied there. A raster longer than the region, a four-component frame, a frame Table 13
   has this crate transform, and a luminance plane are answered in a vector and copied in as
   before (`protocol::encode_response_into`).
2. **The parent's copy out stays, and it is the one copy that cannot go.** Handing the mapped
   region to the image would need three things this design does not have. The kept region is not
   sealed against writes (ADR 4503), so the parent may not form a reference into it: the copy
   through a pointer is what makes a racing worker harmless. The kept region is sent beside the
   next request, so an image holding it would end the keeping, and a fresh region a frame brings
   back ADR 4502's 56 ms of faults. And `pdf-model` owns its samples as a `Vec<u8>` and rewrites
   them in place (`samples_of_frame`). The copy is therefore the parent's own allocation, the
   same 80 MB a decode in place allocates and faults in, plus one pass over it on the pool.

## The probe

ADR 4502's construction, rebuilt: a copy of the tree, never this worktree, timed each stage on
standard error, and a `pdf-sandbox` example decoded the frame in place and through the worker in
turn, the worker warmed by one request. Arm A is HEAD (`585cc526d`, the kept region); arm C is A
with this decision. Fifteen rounds an arm, two passes, A and C alternated, under one
`tools/bounded.sh --lock --clock` hold (four rayon threads), at a one-minute load of about 10, at
the head of ADR 4562's hold. Medians of 30 rounds (32 for the stages), in milliseconds:

| stage | `issue12841` A | `issue12841` C | `22060` frame 11, A | `22060` frame 11, C |
|---|---|---|---|---|
| in place, whole | 76.7 | 78.3 | 45.2 | 45.5 |
| worker, whole | 128.3 | 115.4 | 64.5 | 63.2 |
| request written | 5.3 | 4.9 | 1.4 | 1.4 |
| decode in the worker | 80.9 | 74.9 | 45.5 | 46.6 |
| copy into the region | 17.4 | 0.0 | 7.8 | 0.0 |
| answer read, from the request's end | 98.2 | 84.7 | 53.5 | 52.7 |
| copy out of it | 24.5 | 23.9 | 10.9 | 10.1 |

The copy into the region is gone, and the decode itself is 6 ms quicker on the large frame: it no
longer faults in a fresh raster of its own, and the kept region's pages exist already. The worker's
round trip on `issue12841` fell from 128.3 to 115.4 ms against 77 in place. What is left of the
crossing there is the request (5 ms), the wait for the answer beyond the decode (about 10 ms) and
the copy out (24 ms). A first probe of seven rounds, at a load of 17 to 34, read the same direction
with more spread: the worker's whole 236.2 → 168.4 ms, the copy in 33.1 → 0.

## Consequences

- The worker no longer holds an 80 MB vector beside the region for a direct frame, so its peak
  falls by the raster's size.
- `restart::decode_bands`, `restart::decode`, `cut::decode` and their `_at` forms take a
  `Destination`. The tests hold a raster written into longer given memory to the bytes of a made
  one, with nothing written past it, in bands and whole, and memory too short for it declined.
- ADR 4562 has the A/B taken after this.
