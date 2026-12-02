# 2484 — The media worker audited whole

This is a read-only audit of main at `215900794`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The subject is `pdf-media-worker`, read as the decoder that a hostile document's media reaches. The
questions were these:

- Is every container parse bounded: MP4 boxes per ISO/IEC 14496-12, WAVE, and §13.3's own samples?
- Is every codec's frame and sample size bounded against the worker's memory and time?
- What is decoded in the tree, and what by a dependency? Is each dependency's `unsafe` accounted
  for?
- Is interlaced H.264 handed off by name (A1006)?
- Does the seccomp profile match what the worker calls?
- Does the host receive only samples and frames?

## What was read

- **The whole of `src/`**: `lib.rs`, `bin/pdf-media-worker.rs`, `build.rs`, `worker.rs`, `mp4.rs`,
  `wave.rs`, `sound.rs`, `aac.rs`, `video.rs` and `vui.rs` except its tests, `wire.rs` lines 1-470
  and 690-1316, `client.rs` lines 1-470 and 480-928, and `client/video.rs` lines 1-180 and 355-535.
  The tests of `video.rs` and `wave.rs` were read; those of `sound.rs`, `wire.rs` and
  `client/video.rs` were not.
- **The tests**: `tests/video.rs` (the two address-space measurements).
- **The sandbox**: `pdf-sandbox`'s `Profile::Media`: the ceiling, the descriptor slot,
  `PERMITTED_SCRIPT` and the ring's two narrowed calls.
- **The transport**: `confined-transport`'s `Host::exchange`/`read_frame`, `stream::Budget` and
  `emit_in_ring`.
- **The dependencies**: `rusty_h264-decoder` 0.17.3's SPS parser and reference-list code, its and
  `rusty_h264-common` 0.17.4's lint and `forbid` attributes, and `rusty_aac` 2.1.1's
  `unsafe` under `default-features = false`.
- **The records**: ADRs 3382, 3526 (with A1027), 3528, 3837 and 3843; RFC 0015 section 6; A1006;
  `doc/stack.md`'s AAC and H.264 paragraphs.
- **The standards**: the held ISO/IEC 14496-12:2012 and ITU-T H.264 (V16). The quotations were
  checked against the first, and 7.4.2.1.1 and A.3.1/A.3.2 were checked in the second.

Not read: `wire.rs`'s and `client/video.rs`'s remaining helpers and tests, and `tests/mp4.rs`,
`tests/aac.rs`, `tests/end_to_end.rs` and the conformance walks. The fuzz targets were checked for
their entry points only.

## Already filed, not filed again

- 2339-U01 to U08 (the interlaced hand-off that no window performs; /CT-only viability; MMCO 5
  order).
- 2307-S02 (the host commits up to `MAX_MESSAGE` for a worker's frame).
- 2307-S12 (no fuzz targets for the host-side wire decoders).
- 2307-S16 and 2391-Y10 (a run's wall is set from durations the file states).
- 2315-E12 (`Result<_, String>` on the wire).
- 2364-D03, D12 and D15 (the dependency sweep's scope, the decoders linked into every window, and
  stack.md's "video stays excluded").
- 2365-B04 and B08 (no crate-map row; the line count in prose).
- 2385-W07 and W10, 2389-S01 to S07.

## Findings

Five findings: 0 high, 2 medium, 3 low. The details are in
[`2484-media-worker-audit/findings.json`](2484-media-worker-audit/findings.json).

- **P01 (medium).** Nothing bounds an H.264 stream's `max_num_ref_frames` before the decoder sizes
  its reference list from it. ITU-T H.264 7.4.2.1.1 bounds the field at MaxDpbFrames, at most 16.
  `Profile::Media`'s 256 MiB ceiling was set on that premise. `rusty_h264-decoder` reads the field
  unbounded: its sliding window, its MMCO cap and its frame-number gap fill all keep that many
  frames. A 1080-line clip that states 1000 references grows by about 3 MiB a reference picture
  until an allocation aborts the worker. `vui.rs` already walks every SPS before the decoder does and
  discards exactly this field and the picture size. Picture size is likewise checked only after
  decoding.
- **P02 (medium).** `lib.rs`'s header and the manifest describe the sound-only worker. The header
  says the worker has "no descriptor" and a ceiling "sized against one request". It says the sound
  modules "are the only code here that reads a byte the document wrote". `video` and `vui`, the
  largest readers of untrusted bytes in the crate, are not in that list.
- **P03 (low).** `client.rs` claims that one frame-aligned unit always fits a run. For an odd
  channels × bits, the unit is eight frames. A sound of 65 535 channels at 31 bits is refused with a
  wire-size sentence rather than in Table 305's terms.
- **P04 (low).** `video.rs` says ITU-T H.264 "is not held in `doc/`". It is held (ADR 3537), and
  `vui.rs` cites it.
- **P05 (low).** "from which decoding may start" is quoted as 14496-12's wording and is not in the
  held text. The crate's seven other quotations from it are verbatim.

## What holds

- **The MP4 reader.** It walks a slice, never recursively, and every box counts against
  `MAX_BOXES`. Size 1 (64-bit) is converted with `try_from`, and size 0 runs to the end of its
  parent. Every table's count is checked against its box's bytes before use, and `to_count` caps it
  at 8 × `MAX_ACCESS_UNITS`. The access-unit table is at most `MAX_ACCESS_UNITS`, and each unit is
  checked inside the file. The `stsc` chunk ranges are disjoint, so the walk is linear in chunks.
  `stss` is converted to indices from 0. `elst` is capped at `MAX_EDITS`, and the `avcC`
  parameter sets at 64 KiB. The fixed-field offsets of `AudioSampleEntry` (28 bytes) and
  `VisualSampleEntry` (78 bytes) match 8.5.2.2.
- **WAVE.** It is walked a window at a time: each window advances at least 8 bytes a chunk, and the
  host holds every answer inside the file and moving forward. A `fmt ` chunk is checked for tag,
  width, block alignment and the `SubFormat` GUID.
- **The bounds on the wire.** `read_frame` checks a frame's length against its kind's limit before
  allocating. A sound request decodes at most `MAX_SAMPLES_PER_REQUEST`. An AAC run is bounded by
  samples, frames per unit and channels, on both sides. The host's `decode_*` functions re-check
  every count against the request they answer.
- **In the tree and in dependencies.** The containers, §13.3's samples and the SPS/VUI walk are in
  the tree. AAC and H.264 come from dependencies, both pure Rust; no C is linked, and the decoder
  forbids `unsafe` through its manifest's `[lints.rust]`. `rusty_aac`'s three scalar `unsafe`
  blocks (ADR 3382) and `wide`/`safe_arch` (ADR 3526, A1027) are accounted for.
- **Interlaced H.264.** The decoder refuses MBAFF in the SPS and field pictures per slice, both with
  "interlace" in the sentence. The worker maps both to `FRAME_INTERLACED`/`RunEnd::Interlaced`, and
  a test covers MBAFF.
- **Seccomp.** The worker's calls are `recvmsg` on standard input, `read`, `write`, the allocator's
  `mmap`, `munmap`, `mremap`, `madvise` and `brk`, and the abort path's signal calls. Each is on
  `PERMITTED_SCRIPT` or the ring's two narrowed rules. `openat`, `close`, `mprotect` and any
  executable mapping are absent.
- **What the host receives.** It reads no byte of a container itself. It cuts the file where checked
  answers say, and it receives box places, tables, PCM, pictures through the ring, and escaped
  sentences.

## Fix groups, in order

1. **G1 h264-pre-decoder-bounds** (P01). Refuse `max_num_ref_frames` above 16, and an SPS picture
   above `MAX_PICTURE_PIXELS`, in `vui::sequence`, by name.
2. **G2 crate-docs-truth** (P02, P04, P05). Rewrite the crate header and the manifest description,
   remove the stale "not held" sentence, and drop the non-verbatim quotation marks.
3. **G3 sound-run-framing** (P03). Refuse a format whose frame-aligned unit passes a run, by name,
   or correct the comment and the refusal's sentence.
