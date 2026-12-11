# 2789 — The compute count measured, and DeviceCMYK's corners derived from the shipped press

Lane 7, in `pdf-viewer-lane7` (`main` at `87d582c81`). Two items, the first measured and its lever handed over.

**The count's cost (ADR 6518).** A new example, `compute_count`, draws each page of the turn gate and the
launch gate's documents under `Coverage::Compute` with the shipped bound and with one nothing reaches.
The arms alternate device by device, and every frame's bytes are equal across them. It shows: ISO 32000-2
p101's zoom step encodes in 6.49 ms against 1.26 without the count, and the frame doubles. `issue19802`
adds 2.0 ms and `bug1743245` 33 ms; photographs and meshes do not move. A sound cheaper first answer is
designed in ADR 6518 (a halving-depth bound from the second differences, under a magnitude guard) and not
built.

**The corners (ADR 6517, A2260).** `CMYK_CORNERS` is now `GRACoL2006_Coated1v2.icc` evaluated at its
sixteen corners through `crate::icc`; a test recomputes and prints it. `quorra-assumed-inks.icc` was
regenerated and the ink inverse's reaches re-measured (3.62 / 3.07, 4.34 levels). Every expectation
resting on the corners was re-derived from its own file's chain, never from a render: `pdf-model`'s
`spot_press`, `colour_paths`, `device_solids`, `transparency_groups` (its written-out table; the cube's
mean is now 74.0 of 255), `soft_masks`, `transfer_functions`, `black_generation_paint`,
`pattern_tint_context`, `mixed_paint_context`, `shadings` and `image_masks`; `render-raster`'s
`separation`; the hex corners `ink_search` quotes. One premise moved: §10.4.2.4's EXAMPLE green, `0.2 0.7
0.4`, is outside the shipped press's gamut, so its control is the nearest colour the press reaches,
(53.2, 172.3, 102.3), worked from the corners. The golden moved 34 of 974 pages; two were looked at. At
the corners the converter's shipped press now draws what the window does, and between them it still
moves, three-quarter cyan by 64 levels: `press-assumed` stays a loss (ADR 6517, item 7), and
`pdf-archive-convert`'s `drawn_through_the_intent` and `press_assumed` draw `0.75 0 0 0 k`.

**Ledger and teaching.** §8.6.4.4 and §10.3.2 stay `implemented`, their notes' old figures corrected.
`how-a-page-lands-on-the-screen.md` Stages 3 and 4 were re-read whole against the files as they now
stand; neither states anything the corners decide, so neither changed, and both were stamped.

**Gates.** `final.sh` over the 42 crates that are cargo's reverse dependencies of `pdf-colour` and
`pdf-render`, stamps equal: fmt, clippy, bins, windows, doc, conformance and `pdf-model`'s corpus 0,
raster_golden 0 (held 974, moved 0), nextest 100 (11752 run, the converter's two failed: audit difference
2, expected 0), drawn_while_read 101 on `bug1771477` under load, 0 rerun alone. On the final source, the
two tests moved, `final-c.sh` over `pdf-archive-convert`, stamps equal: fmt, clippy, bins, windows, doc
and the gates worker 0, nextest 0 (1177 run, audit difference 0), conformance 0, archive_corpus 0.
Written after that run; conformance alone rerun on it: 0.

**Left, in order.** (1) ADR 6518's bound, failing first. (2) The oracle re-measured against the new
corners (A2260).
