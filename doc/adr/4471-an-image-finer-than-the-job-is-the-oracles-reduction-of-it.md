# 4471 — An image finer than the job is the oracle's reduction of it

Session 2526. Status: **accepted**. Carries out ADR 4426 point 2's "capped at the job's
resolution (the oracle's reduction above it)"; ADR 0025; ADR 0297.

## Decision

Before an image is encoded, `pdf_render::Image::area_averaged` under the image's placement on the
job's pixels replaces its samples where it answers: the reduction every backend makes before its
own filter, by the function they share, so the package carries the samples the oracle filters and
no more than the printer places. The read-back's own reduction of the reduced image is then none,
since it leaves one to two samples a pixel.

## Consequences

On RFC 0017 §2.2's samples at 300 dpi no image is finer than the job, and the packages move by
bytes. The test places 600 × 450 samples over about 125 × 94 pixels and reads back fewer than half
of them, within one level.
