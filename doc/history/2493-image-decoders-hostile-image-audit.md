# 2493 — The image decoders audited for what a hostile image can make them do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `09b6f3d71`. A read-only audit
of `pdf-model`'s image path, `pdf-sandbox`'s decode dispatch and its JPEG, JBIG2 and JPEG 2000
routes, the `pdf-syntax` filters that produce samples, and the codec dependencies where they size
an allocation from a header, against CLAUDE.md principle 3 and principle 2.

Review: `doc/reviews/2493-image-decoders-hostile-image-audit.md`. Its findings are in
`doc/reviews/2493-image-decoders-hostile-image-audit/findings.json` (`2493-Y01` to `Y08`: 3 high,
4 medium, 1 low). The high ones:

- a soft mask is bounded against the dictionaries' grids and combined on the DCT frames' grids, so
  two 16 x 16 dictionaries over skewed frames allocate about 16 GiB in the host;
- a 16-bit or five-component image under a tint transform converts once per sample, up to 2^28
  calls, with no deadline;
- a JBIG2 halftone grid (65 535^2 u32) and a JPEG 2000 grid of 1 x 1 tiles allocate before any
  bound, and abort whichever process decodes them: the worker, the confined renderer, or the viewer
  under `--no-sandbox`.

What holds: each grid on its own (MAX_SAMPLES, the JPEG frame bound, the JBIG2 page bound, the JPEG
2000 step-down), the depth, `/Decode`, colour-key and Indexed checks, ChainBudget and each filter's
own bound, and the codecs' confinement by default with no silent fall back.

Three Sonnet passes went over the area: a census of prior findings (109), the filters, and the
JBIG2 and JPEG 2000 routes with their dependencies. Findings that rest on a census line say so.
2307-S17, 2491-Q04/Q10, 2313-S06/S08, 2387-Y05, 2466-B05/B06, 2490-N06/N07/N14, the 2142 predictor
readings, 2317-C07 and 2369-G01 to G05 were not re-filed.

No question was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
