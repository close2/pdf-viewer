# 2525 — A document's refused decodes share one allowance, and an unreached tagged page is read in drawing order

2026-12-04, worked in the worktree `pdf-viewer-lane3`, on main at `2380dbf91`. The owner's
`doc/questions/A1711` (finding 2490-N06) and `doc/questions/A1675` (finding 2481-A05). ADRs 4463
and 4464; Q1870.

- A1711: each `Document` keeps one `Allowance` of `syntax/refused-decode-bytes`, set at
  `REFUSED_DECODE_MULTIPLE` (4) × `max_stream_len`. `chain_over` charges it with
  `ChainBudget::spent()` of every refused chain, with `TooLarge` counted at the bound. Successes and
  damaged prefixes are never charged, and neither is `nested_content_source`'s routing probe. The
  charge that crosses the figure records a `Cut`. Every chain not already in the memo is then
  refused as `StreamRefusal::Cut`. `pdf_archive::repairs::CUTS` reads it as not fully read, and
  `pdf-transform`'s exhaustive sentence has an arm for it. Q1870 asks whether "every undecoded
  chain" is the right reading of "further failing chains".
- Test first: `pdf-syntax/tests/wasted_decodes.rs` runs on C8's harness. On main, 64 of 64 `TooLarge`
  bombs and 64 of 64 corrupt-second-stage chains ran to their refusal. After the change, at most 8
  run and the cut is recorded. The control is 64 valid streams one byte under the bound: all of them
  decode, and no cut is recorded.
- A1675: `viewer_core` computes `PageStructure::drawn` for `Tagging::Unreached` too. Only
  *declared* artifacts are left out of it: §14.8.2.2.2 makes all of a marked document's unreached
  content an artifact by absence. `tree::unstructured` says ADR 1393's sentence first, unchanged,
  then the drawing-order disclaimer, then the runs. The accessibility census counts these pages
  apart and still calls text on a *reached* page an invention. Tests first:
  `viewer-accessibility` `tree::a_tagged_documents_unreached_page_publishes_its_text_in_the_order_the_page_draws_it`
  and `viewer-core` `untagged_drawing_order::a_tagged_documents_unreached_page_publishes_its_text_in_page_content_order`.
  The second replaces the test that forbade it. Both failed on main.
- Ledger: 7.4.1 and 14.8.2.5.1 stay `implemented`, and each cites its new test.
- Left: Q1675 option 2 (the unmarked remainder of a reached page); Q1870's answer; N05's recovery
  budget is unchanged.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-syntax, pdf-transform,
pdf-archive, viewer-core and viewer-accessibility. Worker bins 0. nextest `--lib --bins --tests` of
every pdf-syntax reverse dependent (32 crates) under `xvfb-run -a`: 9929 of 9931 passed. The two
failures were this round's own tests; they were fixed and then passed in a rerun of viewer-core and
viewer-accessibility (831 of 831). Against `expected-failures-current.json`: no difference. rustdoc
`-D warnings --document-private-items` 0 for all five crates. `cd fuzz && cargo check --bins` 0.
`cargo test -p conformance` 0 after two `// not a repair:` markers. `state.sh launch`: 37 figures
banded, 0 outside. `state.sh turn`: 36 banded, 0 outside.
