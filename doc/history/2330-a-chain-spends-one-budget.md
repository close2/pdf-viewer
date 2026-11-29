# 2330 — A filter chain spends one budget, a failed object stream fails once, the DCT walks allocate by the frame

Session 2330, 2026-11-28. ADRs 3949 to 3952. Reviews 2307 G3 and 2313 G8, principle 3. Each
hostile input was built by hand, and its test was seen to fail before the fix.

**2307 S05.** `filter::ChainBudget` charges every stage's output against one `max_stream_len`.
Before the fix, three Flate stages of 4 MiB each decoded under a 10 MiB bound
(`tests/filter_budgets.rs`, `Ok(4194304)`). They are now refused, `TooLarge { limit }` naming the
caller's bound. The chain loops in `chain_over`, `xref::decode_direct`, `serialize.rs` and
variable text use the budget.

**2307 S06.** A failed object stream expansion is recorded as an `ExpansionFailure`. Before the
fix, 200 type 2 entries into a 5 MiB stream with no `/First` ran the filter 200 times
(`tests/object_stream_budget.rs`). Now it runs once. A refused `/N` behaves the same.

**2307 S15.** Variable text's program decode takes the document's limits. Before the fix, a 2 MiB
program under a 1 MiB bound was restated. Now it is kept as it stands.

**2313 S02.** `first_scan` records restart markers only, at most one per MCU. Before the fix it
recorded 4 000 000 markers for an 8 x 8 frame of stuffed pairs, and 1 000 000 for a flood of
restart markers. It now records 0, and 1 with the overflow flag set.

**2313 S07.** The cut's pass stops one row past its data; before, it read to bit 32 768 of 800.

**Not reproduced, so not fixed.** 2313 S06: `zune-jpeg` refuses a second SOF at its header, and
both routes read that header first. The input is kept as a test in `image/dct/hostile.rs`.
2307 S17: every in-process raster is RGBA8, so the pixel bound already bounds bytes (4 x 2^28).
An image's own samples are its chain's output, which is bounded by `max_stream_len`. The
16384^2 CMYK 16-bit image is refused, but only after its chain has inflated to the bound. A
byte-priced refusal ahead of that decode is left. 2313 S08 was read by a Sonnet census and not
run. For a bare codestream, hayro's `Unknown` space echoes Csiz, so the budget counts it. A
stated space that disagrees bails `TooManyChannels`. A codestream to confirm this is left.

Fuzz seeds: `pdf-model/tests/hostile-dct/` (`jpeg_bands`), `pdf-syntax/tests/hostile/` (`document`).

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`-p pdf-syntax -p pdf-model`) 0;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the two crates 0 (3669 passed),
matching the empty manifest; rustdoc `-D warnings --document-private-items` 0; fuzz
`cargo check --bins` 0; conformance 484 passed and 1 failed, this record's length (cut; `records`
0). Launch 0: 37 figures banded, 0 outside. Turn 0: 33 banded, 30 judged, 0 outside.
