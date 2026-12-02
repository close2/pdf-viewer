# 2459 — The oracle's held pages, read on this machine's references

Round 2459, in `pdf-viewer-lane3` on main at c254872fa, took the fourteen pages round 2457 left
"no longer contradicted" in `pdf-model`'s `oracle` walk. ADRs 4273 and 4274.

- **The cause ADR 4264 did not name** (ADR 4273): Debian's `mupdf` 1.25.1 is built without colour
  management; every `mutool draw` warns "ICC support is not available", in the walk's own
  `mupdf.log`. Nine pages were convicted by `mupdf` and `ghostscript` both on §10.3's ICC route.
- **The fourteen**: `calrgb.pdf` pages 1, 5, 11, 12 and `issue9940.pdf` to
  `AMBIGUOUS_CALRGB_TO_SCREEN` (§10.3.1); `function_based_shading_cmyk.pdf` pages 1 and 2,
  `postscript_type4_many_outputs.pdf`, `transparent.pdf` and `visibility_expressions.pdf` to
  `AMBIGUOUS_DEVICE_CMYK_CONVERSION` (§10.3.2 NOTE); `issue3694_reduced.pdf` to
  `AMBIGUOUS_GLYPH_SCAN_CONVERSION` (§10.7.1 NOTE); `ICC.1-2022-05.pdf` released (agrees);
  `issue6069.pdf` and `issue6108.pdf` to `CONTRADICTED_ON_A_PAGE_WE_REPORT` — reported since
  c77df9e2d's no-`/Widths` layout (ADR 2898), a commit and not a reference. Two groups are empty
  and keep their notes; `WHOSE_DEPARTURE` lost their rows.
- **The versions, legible**: `READ_AGAINST` names the three references the lists were read on,
  `identify` adds "without ICC support" for such a `mupdf`, the walk prints both, and every
  ratchet's failure carries a paragraph naming a reference that differs. Nothing pinned.
- **`foreign_corpus`** (ADR 4274): both `/Length` notes now name 1.25.1 beside 1.28.4 — it draws
  source and derived identically; 1.28.5 is the one that departs.
- **The walk's later checks**, computed offline from the run's log by replaying
  `check_the_ratchets`' assertions over its verdict lines, and confirmed by the second run's first
  failure: five pages newly not comparable, one leaving it, four leaving
  `AMBIGUOUS_ON_A_PAGE_WE_REPORT`, seven stale `AMBIGUOUS_*` pages and twelve undiagnosed newly
  ambiguous, most of them the same `mupdf` build. Not placed here; the round's report lists each.

**Gates.** Over `-p pdf-model -p pdf-transform`: fmt 0, clippy `-D warnings --all-targets` 0,
rustdoc `-D warnings --document-private-items` 0 (private target), the four `--bins`, nextest
`--lib --bins --tests` and `cargo test -p conformance` as the report states. Walk: `oracle` 101
twice, the second past the contradicted ratchet and at "5 page(s) newly not comparable".

Left: the later checks, in the handover's order, until the walk exits 0.
