# 2680 — The whole faces refuse a prefix, and the conversion's walks made linear

2026-12-09, worktree `pdf-viewer-lane4`, branch `round-2680`, base main `76805417e`. The PDF/A
converter lane: V01's whole-face half, and the queue's conversion-side mediums in order.

- **2380-V01, whole-face half** (ADR 5645); premise confirmed. `face_widths`, the file's own
  program's `shown_widths`/`shown_heights` (behind `restate_metrics`) and `composite::shown_widths`
  refuse a font whose survey kept a prefix (`SHOWN_NOT_ALL_ASKED`); `restate_metrics` asks only
  when the widths or vertical rows failed, and a shared program then gets a copy. V01 is closed.
- **2500-W12** (ADR 5646); premise confirmed and sharper: `/Kids` entries naming no object spent
  no budget. `page_tree::walk` enters each node once, counts every entry, classifies each distinct
  kid once; `update::leaves_under` keeps the reader's multiset count and counts every call.
- **2500-W14** (ADR 5647). `rewrite::walk`'s `replaced` is a map; `glyph_indices::Parents` is one
  search a conversion; `fonts::DirectFonts` finds a written-out direct font by digest then equality.
- **2367-E01** (ADR 5648). `appearance::for_annotation_in` writes `/CA`/`/ca` into the stream as an
  `ExtGState` selected before the first mark; the viewer's own path is untouched.
- **2370-T04** (ADR 5649). A root whose one child is a `Document` keeps it alone: the preserved
  page's `Part` goes inside it, in its `/NS`. `a_page_appended_to_a_tagged_document_is_described_in_its_structure_tree`
  read the old shape (the root gaining a second child) and now reads the new one.
- **2311-T05**. The PDF/A-4 halftone-and-transfer test pins ADR 2998's refusal by name; the
  converter refuses there, so "may preserve or refuse" became "refuses".
- `pdf-archive/examples/dates.rs` enters each directory once by canonical path.
- **Tests fail first** by construction, not by a planted defect: each counts what the old code
  could not give (`1 + k + m` examinations, every call counted, a `Part` under the `Document`,
  an `ExtGState`, a named refusal); W14 has no counting test.
- **Ledger**: §7.7.3.2, §12.5.2 (`departed`, its test list gains E01's test), §14.7.2, §14.8.6.1
  unchanged in status.
- Left for the lane: `/BM` beside `/CA` in a written appearance; a `Document` reached through a role
  map; whether `pdf_model::count_leaves` pays `k × m` on the W12 shape (the model's lane).

**Gates.** One `final.sh` over pdf-transform, pdf-model and pdf-archive: fmt 0, clippy
`-D warnings --all-targets` 0, `platform-check --lint x86_64-pc-windows-gnu` 0, the bins
(pdf-sandbox, pdf-script-worker, pdf-transform) 0, rustdoc private 0; nextest `--lib --bins --tests
-j 8` under `xvfb-run -a` 5 531 of 5 532, the one failure `hostile_host_reads::a_page_of_replies_to_one_note_threads_in_time_linear_in_the_page`,
a clock ratio under four lanes' load that passes alone (1 of 1), the manifest expecting none;
`cargo nextest run -p conformance` exit 100 on this paragraph's placeholder and one blockquote not
verbatim, both fixed, then exit 0 on the rerun. No `fuzz` check: no public type changed.
