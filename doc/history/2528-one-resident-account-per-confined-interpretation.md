# 2528 — One resident account per confined interpretation, with rasters, fonts and saved states as its lines

2026-12-04, worked in the worktree `pdf-viewer-lane3`, on main at `1016ec8c7`. The owner's
`doc/questions/A1745`, `A1715` and `A1719` (review 2498's C4 and R13, fix group F4). ADRs 4485 to
4488.

- The account (ADR 4485) lives in `pdf_model::content::resident`. Its total, `RESIDENT_BYTES`, is
  `pdf_sandbox::INTERPRETER_ADDRESS_SPACE_LIMIT` (4 GiB, now public) less a 1 GiB
  `RESIDENT_HEADROOM`, which is one decode's largest raster before its charge. Its lines are the list
  (still capped by `MAX_LIST_BYTES`), distinct rasters, fonts, colour tables (presses and meshes) and
  saved states. `list_past` asks it. A page past the total is refused as
  `Unsupported::ResidentBytes { lines, total }` and gets a `model/resident-bytes` cut on the channel.
  `Interpretation::resident` carries the lines. Pieces of a divided read each spend a share.
- Rasters (A1715, Q04; ADR 4486): charged once by the address of the samples' `Arc`, at `draw_image`
  and at a stencil's soft mask. One image drawn 10^4 times charges 16 KiB once. Sixteen distinct
  8192² images are refused by name. In a child counted under 3.5 GiB, the tree without the charge
  aborts on the allocator's refusal.
- Fonts (A1719, U05 and U06; ADR 4487): `pdf-font` reports `LoadedFont::resident_bytes` and
  `outline_bytes`, plus `ToUnicode`, `CMap` and `Runs` sizes. It caps kept outlines at
  `MAX_OUTLINE_BYTES` (64 MiB per font), and a glyph past the cap is drawn and dropped.
  `Type3Font::resident_bytes` is new. `FontCache` charges resident size, takes it again at each
  lookup, and is now 4 MiB. The account charges `loaded_bytes` without outlines: charging outlines
  made `tests/replacement.rs`'s fonts line depend on the pages read before. Without the charge,
  1 000 Type 3 fonts sat at 0 bytes under a 64 KiB budget; with it they are evicted.
- Saved states (Q09; ADR 4488): `q` charges a copy's dash array and colour tables, as
  `ColourSpace::resident_bytes` reports them, and `Q` or the stream's end gives the charge back.
- Left: L02 (a Type 0 function parsed once per reference), U02 and U03's caps, and Q09's `Arc`
  sharing of dash arrays and tables.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-sandbox, pdf-colour, pdf-font,
pdf-model, pdf-archive, viewer-core and pdf-transform. Worker bins 0. nextest `--lib --bins --tests`
of those seven under `xvfb-run -a`: 6910 of 6910, no difference against
`expected-failures-current.json`. rustdoc `-D warnings --document-private-items` 0.
`cd fuzz && cargo check --bins` 0. `cargo test -p conformance` 0 once the cut was made in
`repair.rs` and a `// not a repair:` marker was added.
On the tree rebased onto round 2518: `state.sh --round 2528 launch` 0, 37 figures banded, 0 outside.
The turn walk had 1 of 27 judged figures outside, shared-resources p2's step at 13.61 ms over 13.56 at
load 25; eight alternated within-document children against main put it at 10.14 ms against 10.30
(turn 1.748 against 1.749), so it is not a regression.
