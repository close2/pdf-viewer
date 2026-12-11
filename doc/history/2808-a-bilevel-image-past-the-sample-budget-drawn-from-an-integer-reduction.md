# 2808 — A bilevel image past the sample budget, drawn from an integer reduction and said aloud

Lane 3, `round-2808` (`main` after 2800), the owner's A2264 (Q2264 option 1, and a note). ADR 6669.

**The reduction.** A `CCITTFaxDecode` or `JBIG2Decode` image past `MAX_SAMPLES` (2²⁸) is drawn from the
mean of each k × k square of its samples, k the smallest whose grid fits 2²⁷ (half the worker's answer
limit). The worker reduces as rows arrive (`pdf_sandbox::decode::Reduced`), never holding the grid;
`pdf_model::image::reduced` maps each share onto the line between the four-byte route's answers for 0 and
1 (§8.9.5.2): greys, or §8.9.6.2's coverage, one byte a sample, on §8.9.5.1's same unit square. Only with
no `/Mask` or `/SMask`, grey or stencil levels and `/Columns` = `/Width`; else the refusal stands. The
request carries k; the worker refuses a zero, a source past 2³⁰ or an answer past 2²⁷ by name. Said
through `Parts::shortfall` ("drawn reduced: … the mean of a 2 x 2 square of them, 10800x7200 in all").
`pdf.js-9632-0`'s floor plan now draws, black on white, where the page was blank (looked).

**Tests first.** Box filters a sample at a time against reduced decodes (JBIG2 at 2, 3, 7, 64; a random
grid at 2–9; a corpus CCITT scan at 2, 3, 5); a planted 16 400² CCITT image at 8 200² as grey and stencil
under both `/Decode`s, stopped half-way, colour-keyed (refused); 64² unchanged. The reducer's 2.0 s at k = 2
(decode 0.23 s) fell to 0.64–0.78 s counting each row's minority bit, with a byte-piece table.

**On demand**: refused by A2264's leave (ADR 6669): a 37.1 MiB packed grid, a region costs the whole decode,
and `ImageAtDeviceScale` makes whole grids, so a region needs every backend and the confined worker.

**Numbers** (release `safedocs composited`, page one, cold, ABBA, load 39–71): main 0.06–0.07 s, 21–24 MiB,
nothing drawn; this build 1.06–1.33 s, parent 157 MiB, worker 225 MiB (0–2): new work, not a regression.

**Census** (a Sonnet helper, 99 809 files): 276 063 bilevel images, 44 past 2²⁸, four past 2³⁰ (refused;
three are hostile shapes). `GHOSTSCRIPT-702872-0`'s 23 796 × 34 584 masks stay refused by name: `/Columns`
23 800 is Table 11's padding. **Walks**: `how-a-page-lands-on-the-screen.md` Stage 1 re-read whole,
nothing false, stamped. Ledger: 7.4.6, 7.4.7, 8.9.5.1, 8.9.6.2 implemented → implemented (code, tests).

**Gates.** `final.sh`, one stamp start to end, 38 packages (`pdf-sandbox` and its cargo reverse
dependencies): fmt 0, clippy 0, bins 0, Windows lint 0, nextest 0 (9407 run, 9407 passed; `audit-diff` 0
of an empty manifest), doc 0, conformance 100, fuzz 0, `corpus` 0, `raster_golden` 0, `drawn_while_read` 0.
Conformance's four: the two record gates (record written after), ADR 3477's census (seven defaults in
`reduced.rs` unmarked) and `hostile_shapes`' 400 ms spin read under 50 ms of processor time at load ~40.
Marks added after (comments): fmt 0, `pdf-model` clippy and rustdoc 0; conformance on this record 1
twice (its length), then 1 then 0: the spin again, which alone passes three of three.

**Left, in order.** (1) `/Width` to the worker, for a padded `/Columns`. (2) A region-carrying
`ImageAtDeviceScale`, if the owner wants zoomed detail. (3) The reduction under a `/Mask` or `/SMask`.
