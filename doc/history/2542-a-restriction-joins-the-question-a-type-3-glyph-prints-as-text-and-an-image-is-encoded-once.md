# 2542 — A restriction joins the one question, a Type 3 glyph prints as text, and an image is encoded once

2026-12-05, worktree `pdf-viewer-lane6` on main at `de887c35e`. RFC 0017 §6's phases 2 and 3.

- **The restriction joins the question (ADR 4569).** Under `--choose`, `Event::Asking` (Table 22
  bit 3, then bit 12, at `ask`) is held and answered yes for the interpretation only; the job's
  one `TaskDialog` names each restriction (`Restriction: …`) and then every loss. Yes prints,
  status 1; no spools nothing, status 4 where a restriction was named, 5 where only losses were.
  A silent job still refuses, status 4. Planted: the old refusal fails the unit test.
- **Type 3 glyphs as runs (ADR 4570).** Under the print intent, a Type 3 glyph shown from content
  whose description added exactly one `Fill` to the list is marked: outline the fill's `Arc`,
  transform the fill's own, so the mark changes nothing drawn and the rebuilt font holds the
  description's own path. The criterion is one fill, not `d1`-without-colour: two overlapping
  nonzero fills are not one nonzero fill. A description of more commands stays its paths
  (geometry shared by content as before); a `Canvas` resource is drawn only through a
  `VisualBrush`, a brush a consumer may rasterise, and needs transforms the list does not hold
  relative to the glyph — rejected, argued in the ADR. Fixture `type3_text` (`aab`: `a` one fill
  with a hole, `b` two fills) reads back `aa` as text; planted: marks off, the text is empty.
- **Keyed PNGs (ADR 4571).** A list's own samples are keyed by `Arc` address, then by content,
  before encoding; `Written::samples_encoded` counts. Planted: three encodings for one image.
- **Samples, 300 dpi**, writer time, HEAD's writer then this one, two runs each; sizes equal:

| sample | package | write, before | write, after |
|---|---|---|---|
| SampleTransparent | 196 667 B | 41, 43 ms | 40, 40 ms |
| price | 501 007 B | 102, 96 ms | 87, 106 ms |
| eog-1200dpi | 4 632 894 B | 720, 793 ms | 770, 749 ms |
| ausgabe1-evince | 1 984 326 B | 1 095, 1 098 ms | 555, 597 ms |

- **CI** (round 2540 holds `ci.yml`): `print_fixtures` now writes `type3-text.pdf`; the
  `print-windows` job's `foreach ($name in @('filled-form', 'vector-page'))` should add
  `'type3-text'`, and its `--choose` step's expectation stands as record 2537 left it.
- **Ledger**: no row moves (§9.6.4 stays `implemented`; ECMA-388 is not ledgered).
- **Left**: the C ABI (RFC 0017 §4.1; the job must first move into `print-windows`' library). Q1940 is answered (A1940: Editable, as built).

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`pdf-model`, `pdf-render`, `print-job`,
`print-windows`, `viewer-core`, `viewer-confined`) 0; `platform-check.sh --lint
x86_64-pc-windows-gnu` 0; clippy `print-windows` `x86_64-pc-windows-msvc` 0; `pdf-sandbox --bins` 0;
nextest `-j 8 --lib --bins --tests` of the same set 4 628 passed, 27 skipped, no manifest
difference; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 0 (first run 2 failures, both this round's: the record's length and an unmarked default; fixed).
