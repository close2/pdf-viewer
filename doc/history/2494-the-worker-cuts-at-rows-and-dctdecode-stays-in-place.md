# 2494 — The worker cuts at rows, and `DCTDecode` stays in place

Round 2494, in `pdf-viewer-lane3` on main at `0c9cbbff5`, built the owner's A1614. It also fixed
four audit findings on the same code. ADRs 4319 to 4323 record it, and `doc/questions/Q1727` asks
what comes next.

- **2493-Y06 (ADR 4319).** A frame is priced by its working set: the raster, plus, for a
  progressive frame, one 16-bit plane a component. That holds in place and in a worker, and a
  worker is sized by the same figure. `hostile_codecs.rs`' 16384 × 16384 progressive frame was
  answered on main, with gigabytes of address space; it is now refused by name.
- **2466-B06 (ADR 4320).** The parent sizes a frame from its header alone. A `DNL` height is taken
  at the most it could be, and the walk over the scan is the worker's.
- **2493-Y03 (ADR 4322).** JBIG2 region, halftone-grid and pattern-dictionary headers, and a JPEG
  2000 tile grid past A.4.2's 65 535 tiles, are refused before the codec is called. On main the two
  fixtures failed by other sentences ("missing required pattern dictionary", "unsupported marker").
  So they pin the refusal's name, not the allocation itself.
- **2485-O08.** `Received::region` gives back every stray, and the region too, before it answers
  the first refusal (`give_back_every`, unit-tested with a refusing stub).
  `inherited-descriptors`' header, its description and `callers.rs` now name `give_back`.
- **Row bands in the worker (ADR 4321).** Every frame is cut at its rows where it has no restart
  interval, and a luminance plane is cut too.
- **The A/B (ADR 4323).** The whole turn file was walked, alternated, in one clock hold. B
  (switched) missed 8, 8 and 7 of 36 figures in its three walks. The medians were 454 ms for `22060`
  against A's 136, and 191 ms for `issue12841` against 95. So the switch was reverted, `zune-jpeg` stays in the document
  process's group, and the pool waits for Q1727. The pool cannot help `issue12841`'s single frame.
- **Trap.** A test that `panic!`s with `{:?}` of a decoded image prints gigabytes of text into
  `nextest`'s capture, and `cargo-nextest` reached 20 GB resident before it was killed. Assert on
  the error. Never format an `Ok` raster.

**Gates.** Over `pdf-sandbox`, `pdf-model`, `inherited-descriptors`, `pdf-transform`,
`viewer-confined`, `confined-transport`, `pdf-media-worker` and `quorra-sound`: fmt 0, clippy
`-D warnings --all-targets` 0, the four crates' bins 0, nextest `--lib --bins --tests` 5236 of 5236
(nothing in `expected-failures-current.json`), rustdoc of the three touched crates 0, `fuzz` check 0,
`cargo test -p conformance` 0.
