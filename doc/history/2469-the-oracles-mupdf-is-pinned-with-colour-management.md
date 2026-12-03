# 2469 — The oracle's `mupdf` is pinned with colour management

Round 2469, in `pdf-viewer-lane4` on main at 0c9cbbff5, carried out the owner's `doc/questions/A1613`:
build `mupdf` 1.28.0 with its bundled `lcms2mt` in user space, point the oracle walk at it, and
re-read the held lists against it. ADRs 4309 and 4310.

- **The build** (ADR 4309): `tools/build-mupdf.sh` downloads `mupdf-1.28.0-source.tar.gz` from
  mupdf.com's archive, refuses it unless its SHA-256 is the one mupdf.com publishes, unpacks it into
  an emptied directory and builds `install-apps` with the X11 and GL viewers off and
  `USE_SYSTEM_LCMS2=no`, under `tools/places.sh`'s new `PDF_VIEWER_MUPDF`. It then asks the new
  `mutool` whether it warns "ICC support is not available", and it does not. The script was run a
  second time into a throwaway root to check it reproduces.
- **One setting** (ADR 4309): `pdfref`'s `Reference::program_path` reads `PDFREF_MUTOOL` for
  `mupdf`; the renders, the version line, the text extractor, `save_round_trip`'s witness and
  `foreign_corpus`'s `mutool show` all go through it. `tools/state.sh` and `tools/batch.sh` export
  it as the pinned build. The walk prints it and refuses a `mutool` without colour management
  before it draws a page; the probe names `-F png`, because 1.28.0 stops before making its context
  on an output whose format it cannot tell. `READ_AGAINST` names `mutool version 1.28.0`.
- **The lists** (ADR 4310): the eleven pages ADR 4273 moved for the ICC-less build are contradicted
  again in their notebook groups; `IOGP-373-07-02-2026-07-v74.pdf` joins
  `CONTRADICTED_DEVICE_CMYK_CONVERSION`; `text_field_own_canvas_calc.pdf` page 3, `checkbox_no_
  appearance.pdf` and `issue20453.pdf` are pages one reference draws; `bug1978317.pdf` and
  `issue18986.pdf` have one reference reaching them; `issue9418.pdf` is a recovered page judged on
  two readings; six pages agree and leave their groups; `freeculture.pdf` page 2 rejoins its book.
  Two groups: `AMBIGUOUS_ALPHA_MASK_OUTSIDE_ITS_GROUP` (§11.6.5.1 decides every pixel, and ours is
  its answer) and `AMBIGUOUS_JPEG_DECODER_TOLERANCE` (ISO/IEC 10918's latitude).

**Gates.** Over `-p pdfref -p pdf-model -p pdf-transform`: fmt, clippy `-D warnings --all-targets`,
rustdoc of `pdfref` (private target), the four `--bins`, nextest `--lib --bins --tests` and
`cargo test -p conformance`, as the round's report states. The walk: first run 101 at the
contradicted ratchet with every later check computed offline from its log; the second, on the
placed lists, exits 0.

Left: nothing of A1613's; `foreign_corpus`'s `/Length` notes were read on 1.25.1 and 1.28.4, and
its next walk runs on 1.28.0.
