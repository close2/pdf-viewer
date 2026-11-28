# 2329 — A redaction reads its written file back, enters a tiling cell, and keeps no field value

Session 2329, 2026-11-28. ADRs 3945 to 3948. Review 2324 findings D09, D01, D03, D04 and D05,
under A834: a redaction removes and never covers.

**D09.** `tests/redact.rs`'s `redact_within`, which every redaction in that file goes through,
now runs a whole-file scan that is independent of the removal. It reads from the source what each
region covered: the words of every placed code whose box meets a region, if the source shows them
nowhere outside one, and the image samples under the region. It then searches the output's raw
bytes, every string under five readings, every decoded stream, the codes the output places in the
region, and every image sample under it. It was calibrated by a plant: one kept code in
`text.rs` failed 28 tests through the scan. In production, `redact/verify.rs` writes the output
into memory and opens it again. It walks each redacted page under its region with the removal's
own walk, and refuses the output when a code, an image sample or an inline image is still held
there. Plants of a kept code and an uncleared image produced 35 and 34 refusals. Its cost on the
corpus's five `/Redact` fixtures (veraPDF, release build, 50 applies each): 0.28 to 0.57 ms per
apply with the check, 0.19 to 0.36 ms without it.

**D01.** A path painted with a tiling pattern now enters the cell at the tiles the region meets
(`redact/tiling.rs`). A cell drawn once has its images cleared under the region. A repeated cell
holding an image, and any cell showing text, an inline image, a shading or a form, refuses the
page by name. Before the fix the scan caught the cell image that was kept.

**D03 and D04.** A choice field loses `/I` with `/V`. A button field's other widgets that are on
are written `/AS /Off`. A text or choice field's other widget that still draws the value is named
in a warning. **D05.** A cleared image loses `/Metadata` and `/OPI`, and the report names both as
a departure. Each new test was seen to fail with its fix planted out. D11 and a glyph filled with
a tiling pattern are left. D02 waits for Q1188.

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`-p pdf-transform -p pdf-model -p
conformance`) 0; `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the three crates 0 with
5178 passed, which matches the empty manifest; `cargo test -p conformance` 0 (485 passed);
rustdoc `-D warnings --document-private-items` 0. The fuzz check is not owed, because no public
type changed. `state.sh --round 2329 launch` 0: 37 figures banded, 0 outside.
