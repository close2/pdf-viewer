# 2461 — `DCTDecode` moves into `pdf-sandbox`, and the crossing is priced

Round 2461, in `pdf-viewer-lane3` on main at `9f8d7d489`, took the owner's A1129 option 2 as far
as the measurement allowed. ADR 4283 records the decision, and `doc/questions/Q1609` asks the rest.

- **The codec moved.** `zune-jpeg` and everything that reads a codestream (Table 13's ranking, the
  `DNL`, both band plans, the hostile walks) moved from `pdf-model/src/image/dct*` into
  `pdf-sandbox/src/jpeg*`. `pdf-model` no longer depends on `zune-jpeg`. `Request::Jpeg` and
  `Decoded::Jpeg` cross the pipe (magic `PDFSBX05`), and a frame past the ordinary worker's 2^26
  samples goes to a worker sized for it. `tests/jpeg_decode.rs` holds the worker's answer equal to
  the in-place answer on seven fixtures, a refusal as a sentence, and a 4200 × 4100 frame routed to
  a larger worker.
- **The failing tests first.** The worker tests did not compile on main. `unsafe_dependencies.rs`
  gained the placement check, which was red on `zune-jpeg` while its row named the document's
  process and only `pdf-sandbox` linked it. The final check is narrower: a row that claims the
  confined worker must name packages that only `pdf-sandbox` links. Planting `flate2` in that row
  names it.
- **The A/B in one hold, load 16 to 49.** Launch, A B B A: two counted frame figures fell below
  their bands, because the decode left the process (WTPDF 41289 to 35772 thousand instructions,
  bug1815476 63781 to 46435). The clocks separate nothing. Turn, A then B: every JPEG row went
  outside its band. `issue12841_reduced.pdf` took 100.9 ms on A and 450.8 ms on B; `22060` took 152.1
  and 636.0, `issue13931` 100.6 and 222.5, `issue14415` 36.0 and 54.1. The causes are a whole-frame
  decode on one core, one worker for every image of a page, and 80 MB through a pipe.
- **So page one does not cross.** `pdf-model` decodes through `pdf_sandbox::jpeg::decode_in_place`,
  its old route, and `zune-jpeg`'s row stays in the document process's group under option 1. Q1609
  recommends threads in the decoder worker together with the raster in shared memory, then a new
  measurement.

**Gates.** Fixed set `-p pdf-sandbox -p pdf-model -p pdf-transform -p pdf-jpx-write -p
conformance`, final source: fmt 0, clippy `-D warnings --all-targets` 0, `pdf-sandbox --bins` 0,
`-p pdf-sandbox -p pdf-media-worker -p pdf-transform -p quorra-sound --bins` 0, nextest `--lib
--bins --tests` under `xvfb-run -a` 0 (5002 of 5002; `expected-failures-current.json` is empty,
difference none), rustdoc `-D warnings --document-private-items` 0, `cd fuzz && cargo check
--bins` 0, `cargo test -p conformance` 0 (496). `tools/state.sh --round 2461 launch` 0 (0 of 37
outside); `tools/state.sh --round 2461 turn` 101 (3 of 36 outside, which ones its filter did not
print; main's own run in the hold had one).

Left: Q1609's construction and its turn A/B. Until then, the two downward frame figures are not
banded, because main does not take the route.
