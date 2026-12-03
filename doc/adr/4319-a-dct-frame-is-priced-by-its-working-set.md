# 4319 — A `DCTDecode` frame is priced by its working set, not by its raster

Session 2494. Status: **accepted**. Context: audit 2493 Y06; ADRs 4283 (the worker sized for a frame),
1333 (a worker started for a budget); `CLAUDE.md` principle 3 ("Explicit memory and time budgets").

## Context

Both routes held a frame to its raster: `MAX_PIXELS` × 4 bytes in place, and in the worker the
samples it was started for at four a pixel. A progressive frame (ISO/IEC 10918-1 G.1.1) is not
decoded into its raster alone. `zune-jpeg` allocates one plane of 16-bit coefficients a component
before it reads a scan, and keeps them to the last scan. A four-component progressive frame of
16384 × 16384 states 2 GiB of coefficients beside a 1 GiB raster in a header of a few hundred bytes.
In place nothing bounded it but the machine. The worker chosen for it would have been given 16 GiB of
address space, so its ceiling did not bound it either.

## Decision

1. **`FrameHeader::working_set`** prices a frame at its output, plus, for a progressive frame,
   `components` × 2 bytes on its grid rounded up to 32 samples. 32 is the largest MCU that B.2.2's
   sampling factors make. A component sampled at full resolution is never priced under what it is
   given, and a subsampled one is priced over.
2. `within_bounds` refuses a frame whose working set is past what the decode was sized for, before
   the decoder reads a scan, in a sentence naming the bytes. In place that is `MAX_PIXELS` × 4. In
   a worker it is the samples it was started for.
3. `worker_samples` sizes a worker by the same working set, capped at `MAX_PIXELS` × 4. The largest
   worker therefore holds the same frames the in-place decode does, and no others.

## Consequences

A progressive frame of more than about 107 million pixels in three components, or 89 million in
four, is refused where it was decoded before. No corpus row comes near either. The ordinary worker
sends a progressive frame past about 6.7 million pixels to a worker sized for it.
`tests/hostile_codecs.rs` holds the 16384 × 16384 frame to a refusal by name and an address-space
peak under 256 MiB.
