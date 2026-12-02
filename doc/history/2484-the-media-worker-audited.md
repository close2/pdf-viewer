# 2484 — The media worker audited

2026-12-02. This was a read-only audit of main at `215900794`. I worked in the worktree
`pdf-viewer-audit`. The subject was `pdf-media-worker`, read as the decoder that a hostile
document's media reaches: the MP4, WAVE and §13.3 parsers, the AAC and H.264 sessions, the wire's
two halves, `Profile::Media`, and the two decoders' `unsafe` and limits.

The review is `doc/reviews/2484-media-worker-audit.md`. Its findings are in
`doc/reviews/2484-media-worker-audit/findings.json`: `2484-P01` to `P05`, 2 medium and 3 low.

- **P01.** Nothing bounds an H.264 stream's `max_num_ref_frames` (7.4.2.1.1: at most 16) before the
  decoder sizes its reference list from it. A 1080-line clip can therefore drive the worker into
  its 256 MiB ceiling. `vui.rs` reads past the field and discards it.
- **P02.** The crate header still describes a sound-only worker with no descriptor. It also omits
  `video` and `vui` from its list of what reads document bytes.
- **P03.** "One unit always fits a run" is false for odd channels × bits.
- **P04.** `video.rs` says H.264 is not held. It is held (ADR 3537).
- **P05.** One 14496-12 quotation is not verbatim.

What holds:

- Every MP4 table is checked against its box before use. The box walk is counted and is not
  recursive, and 64-bit and size-0 boxes are handled.
- The WAVE walk always moves forward inside the file.
- Every reply is re-checked by the host.
- No C is linked, and the dependencies' `unsafe` is accounted for in ADRs 3382 and 3526.
- MBAFF and field coding are handed off by name.

The earlier media, sandbox, dependency and wire findings (2307, 2315, 2339, 2364, 2365, 2385, 2389
and 2391) were not filed again. Nothing was fixed, and no question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed no
code: it added one review, its findings file and this record. No gate ran (0 of 0).
