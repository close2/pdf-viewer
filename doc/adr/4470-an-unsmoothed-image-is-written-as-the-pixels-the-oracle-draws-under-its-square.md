# 4470 — An unsmoothed image is written as the pixels the oracle draws, under its square as a clip

Session 2526. Status: **accepted**. Supersedes ADR 4426 point 3; ADR 2100; ISO 32000-2 §8.9.5.3,
§10.7.4; ECMA-388 sections 13.3, 18.

## Context

ADR 4426 point 3 enlarged a magnified `/Interpolate false` image by a whole factor,
nearest-neighbour, "until a sample covers at most one device pixel, so a consumer that smooths
cannot blur it". That bounds the blur to one device pixel at each sample boundary but does not
remove it: a consumer's filter still mixes the two samples either side of a boundary across the
pixel that straddles it, and §10.7.4 says which one that pixel takes — "the position of the centre
of such a pixel […] shall be mapped back into source space to determine how to colour the pixel".
The read-back, which draws every image as smoothed (ECMA-388 states no filter), would differ there
by a fraction of the two samples' contrast, past ADR 4448's one level. The construction was not
built to measure it; the clause decides the pixel, so no enlargement can.

## Decision

1. Where the oracle draws an image by pixel centres and the read-back would not
   (`classify::by_centres`), the writer asks `render_cpu::unsmoothed_on_device` — the oracle's own
   choice of sample, `centres::draw`'s, made public — for one straight RGBA sample per job pixel
   over the pixels the image's square can reach, and writes them as an image at whole job pixels
   under a canvas whose clip is the image's unit square under its matrix.
2. Inside the square a consumer at the job's resolution has nothing to resample; the square's edge
   is the clip's, which both draw as any clip. Any placement qualifies, turned and sheared ones
   included.
3. The `UnsmoothedImage` construct is removed: nothing produces it.

## Consequences

The image costs the job's pixels, not its source samples: the package is tied to the job's
resolution, which every fallback already is. `eog-1200dpi` goes from one whole-page raster to
vectors and this image, 4.68 MB to 4.63 MB, byte-equal on read-back; `price` and `ausgabe1-evince`
lose their last image regions, within one level. The test plants the source grid and fails.
