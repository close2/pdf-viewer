# 2475 — The GPU rasterizer and the JPEG 2000 writer audited whole

2026-12-02, worktree `pdf-viewer-audit`, on main at `d9b86e262`. This was a read-only audit of
`render-raster` (about 8,300 lines of `src/`) as the lane page one draws on, and of
`pdf-jpx-write` (about 1,800 lines, never audited before) against ISO/IEC 15444-1. It looked at
the device's section and lock, the launch path, refusals, allocation bounds, cache keys, agreement
with §8 and §11, and the codec's markers, coders and boxes.

Review: `doc/reviews/2475-gpu-rasterizer-and-jpx-writer-audit.md`, with findings `2475-R01` to
`R13` (1 high, 2 medium, 10 low).

- **R01.** Device memory is freed after the Lifetime section ends. `QuorraRasterizer` and
  `QuorraWindowRenderer` declare `device` before their retained scenes and video resources, and
  `viewer-device`'s `Window` drops its textures after joining the render thread.
- **R02.** One device-wide resource generation lets every chrome rebuild re-encode the page's
  retained scene on the next frame. Filed as a measurement first.
- **R03.** The image cache key omits width and height, and the confined host interns samples by
  their bytes.
- **R04 to R13.** A mask body realised under the knockout state; an eviction leak; video OOM
  scopes and sections; `layer_texture` unchecked; the tiled path's residue and stitching; a
  refusal's spaces; a stale divergence comment; `around`'s `Lsiz`; no test of a second precinct.

The JPEG 2000 writer's markers, Table C.2, Annex D's contexts, B.10's packets and Annex I's boxes
were checked against the standard's text and found right.

Already-filed findings (2313-S01, 2317-C04, 2338-V02, 2327-H01) were not filed again.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
