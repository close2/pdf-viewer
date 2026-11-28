# 2338 — The GPU raster path audited against the CPU oracle

A read-only round on main at `32d903836` that built nothing and ran no device. It worked in the
worktree `pdf-viewer-audit3`. It audited `render-raster` and `raster-gpu` against the CPU oracle
`render-cpu` and against ISO 32000-2 §8.5, §8.7, §8.9, §10.7 and clause 11. It covered the stroke
parameters, the fill rules, the thinnest line, image sampling, precision, the comparison gates'
tolerances, the refusal path and the lock. The review is `doc/reviews/2338-gpu-raster-audit.md`,
and its findings are in `doc/reviews/2338-gpu-raster-audit/findings.json`: 8 findings, none high,
3 medium and 5 low.

- **The most serious is V02.** The backends meet a group's shape with its blit clip by different
  rules. `render-raster` drops `/AIS`'s `alpha_is_shape`, so the device multiplies where §8.5.4 and
  the oracle intersect. The project's own census counts 51 clipped groups on 8 corpus documents.
- **V01.** The swapchain format may fall back to an sRGB format, which encodes the page twice.
- **V03.** `quorra-confined`'s processor route past `WARN` is said only in the trace.
- **V04 to V08.**
  - A declined function shading is said only in the trace (V04).
  - The `f16` winding bound is argued on the final winding rather than on the fan's partial sums
    (V05).
  - The corpus gate's bounds are twice as loose as the ones it cites (V06).
  - Some tolerances are bare (V07).
  - Some tests skip silently (V08).
- **What holds.** These hold as derivations:
  - the miter ratio, the caps, the joins, the thinnest line and the §10.7.5 fit;
  - anisotropic strokes, which are expanded in path space;
  - image filtering, resolved per placement on premultiplied textures;
  - the 8-bit intermediates, which both backends share;
  - the thin-mark admission, derived from the sample pattern;
  - the lock's device-only sections.

Reviews 2038, 2171, 2194, 2248 and 2307 to 2336 were checked for overlap. None of their findings is
filed again. No owner question was needed.

**Gates.** The brief made this round read-only, with no `cargo` command of any kind, because disk
is the machine's limit and the lane has no build directory. The round changed documentation only.
No gate ran (0 of 0).
