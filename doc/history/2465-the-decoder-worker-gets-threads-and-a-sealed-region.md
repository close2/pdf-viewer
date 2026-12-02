# 2465 — The decoder worker gets threads and a sealed region

Round 2465, in `pdf-viewer-lane3` on main at `a1771fc78`, built the owner's A1609: Q1609's
constructions 1 and 2 together. ADRs 4303 to 4306 record it, and `doc/questions/Q1614` asks the rest.

- **Threads (ADR 4303).** `Profile::Decoder` takes the interpreter's `clone` rule and `clone3`'s
  `ENOSYS`, plus `rseq`, `set_robust_list` and `sched_getaffinity`. The third came from `strace`: the
  standard library asks it of every thread it starts. The parent passes `--threads` and
  `MALLOC_ARENA_MAX=1`. The worker builds an unnamed pool after confinement and decodes in bands.
  The allowance's wait is divided among the threads. The failing test came first:
  `a_confined_decoder_starts_threads_and_no_process`, whose thread died with status 31.
- **The region (ADR 4304).** On Linux the worker's standard input is a socket pair. A `memfd` sealed
  against shrinking and growing goes beside each `DCTDecode` request. The worker writes the bulk,
  unmaps it and gives the descriptor back (`inherited_descriptors::give_back`, with no `fcntl`). The
  parent seals writes, checks the seals, the size and the length, then maps and copies once. The
  protocol's bulk handling is generic (magic `PDFSBX06`). `region.rs` and `protocol.rs` tests come first.
- **Audit 2466.** B02: neither the decoder nor the interpreter maps memory executable (ADR 4305),
  with the decoder's executable mapping as the test that failed first. B05: the parent holds a
  `DCTDecode` answer to its kind, width and size before it reads the region. The lines are not held,
  because a `DNL` redefines them (`a_dnl_marker_defines_or_redefines_the_frames_number_of_lines` caught
  a grid check). B06 is left: the `DNL` walk still runs in the parent to size the region.
- **No measurement, so no switch (ADR 4306).** A and B release exports were built, and six
  alternated walks over the five JPEG rows were queued under one clock hold. The hold waited past
  the round's wall behind another lane's. `pdf-model` keeps `decode_in_place`. Q1614 has the
  prepared A/B and one cost: several JPEGs without restart intervals queue through one worker.

**Gates.** Fixed set `-p inherited-descriptors -p pdf-sandbox -p pdf-model -p pdf-transform -p
pdf-jpx-write -p pdf-media-worker -p confined-transport -p pdf-script-worker -p viewer-confined`:
fmt 0, clippy `-D warnings --all-targets` 0, the four crates' `--bins` 0, `pdf-sandbox --bins` 0.
nextest `--lib --bins --tests` under `xvfb-run -a` was 0 (5223 of 5223; the manifest is empty, no
difference). rustdoc `-D warnings --document-private-items` 0, `cd fuzz && cargo check --bins` 0,
`cargo test -p conformance` 0. `state.sh launch` and the raw turn walk were not run, because the
clock lock never came.

Left: Q1614's A/B and decision; B06, the `DNL` parse moved into the worker.
