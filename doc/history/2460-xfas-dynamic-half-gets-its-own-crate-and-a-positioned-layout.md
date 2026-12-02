# 2460 — XFA's dynamic half gets its own crate, and a positioned layout

2026-12-02, worktree `pdf-viewer-lane4`. The first dynamic-half round under the owner's
`doc/questions/A1607`. ADRs 4277 and 4278.

- **The decision (ADR 4277).** A1607 recorded: XFA 3.3's binding and layout in a crate with no PDF
  types, `xfa-form`, replacing `doc/todo/78` section 4's `xfa-layout` over `pdf-model`; what
  "unstable" means (the crate's *Stability* section, a version below 1.0) and what ends it (an ADR
  once chapter 8 is covered and the conversion measured, with the C ABI beside it).
- **The move.** `xml`, `template`, `datasets`, `config`, `locale`, `canonical`, `picture` and
  `merge` left `pdf_model::xfa` with their 64 tests; `pdf-model` depends on `xfa-form` and
  re-exports what callers name. Cut at the boundary: `RepairClass` notes became `template::Noted`
  (recorded by an exhaustive match), the `submit`'s reading split from its §12.7.6.2 action,
  `ResourceError` became `PacketError`, and XML's reference expansion is written once, in
  `xfa_form::xml`. Failing first: `xfa_form_boundary` (no such package); planted with `pdf-syntax`,
  it names `pdf-syntax` and `pdf-pki`.
- **The positioned layout (ADR 4278).** `template::geometry` reads the box model, the font, `draw`s
  and `contentArea`s in the template's one pass; `layout::lay_out` places page one by pages 264–289:
  offsets, anchors, margins, fixed and growable sizes, growth from the anchor, areas, text lines,
  presence. 17 tests and 3 of the reading, each naming its page; anchors and margins planted out,
  three fail.
  Flowed containers and over-wide lines are declined by name. Text is measured by the host's
  `TextMetrics`.
- **The census's reach.** `repair_census` read `pdf-model`'s XFA readers and would have stopped at
  the move; it now reads `xfa-form` too.

Ledger: no row moves; nothing a page draws changes, and nothing on the launch path calls the layout.

**Gates.** Over `-p xfa-form -p pdf-model -p pdf-formcalc -p pdf-script -p pdf-script-worker
-p pdf-transform -p viewer-core -p viewer-host -p conformance`: fmt 0; the four workers' `--bins` 0;
clippy `-D warnings --all-targets` 0; nextest `--lib --bins --tests` 6361 of 6361 (0 failed, 0
expected); rustdoc of `xfa-form` and `pdf-model` 0; fuzz `cargo check --bins` 0; `cargo test -p
conformance` 0 after one fix (a census site marked); the counted launch 0: 37 figures banded,
0 outside.

Left, in order (`doc/todo/78` section 4b): the conversion into the display list with a host
`TextMetrics` and page one's launch cost; `para` and line breaking; flowed layout; content-area
filling and pagination; drawing; scripts through data.
