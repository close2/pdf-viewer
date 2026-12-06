# 2568 — The PDF/UA check reads part 2's annotations and containment, and part 1's role map

2026-12-06, worktree `pdf-viewer-lane4` on main at `22bf9e6f0`. `doc/todo/81`; record 2564's 60
inputs veraPDF fails and our check passed, in its order: part 2's annotation rules, 8.2.4's
containment paragraph, part 1 7.1's role map, 7.4.4 and 7.5.

- **Part 2 section 8.9 (ADR 4753)**: deprecated types (8.9.1); no marked-content reference into an
  appearance stream (8.9.2.1); an `Invisible`, or `NoView` without `ToggleNoView`, annotation, a
  zero-sized widget and a printer's mark are artifacts (8.9.2.2, 8.9.2.4.13, 8.9.2.4.14); markup,
  projection and real-content watermarks under `Annot` (8.9.2.3, 8.9.2.4.16); no popup in the tree
  (8.9.2.4.9); ink, screen, 3D and rich media `/Contents` (8.9.2.4.8, .12, .19); `/Alt` repeats
  `/Contents` (8.9.4.2). Part 1 7.18.1's exemptions are no longer applied to part 2.
- **Containment (ADR 4754)**: ISO/TS 32005 Table 5, transcribed and checked column against column,
  read of every part 2 element and its parent after role mapping; `ø*`, `‡` and content items not read.
- **Part 1 7.1 (ADR 4755)**: every chain ends at an ISO 32000-1 standard type, no standard type is
  remapped, `/Suspects` is not true. **7.5 (ADR 4756)**: where `Headers` and IDs do not determine a
  table, each `TH` states `Scope`. **7.4.4** stays as ADR 4609 decided.
- Seven fixture tests in `pdfua/tests.rs`, each with passing and failing halves.
- **The 60**: 11 leave (7.1 ×6, 7.5 ×4, 8.9.2.2 ×1), 49 stay, none newly refused while veraPDF passes.
  Stay by the clause: `7.1-t06-fail-a` (`LI` mapped to itself, as `8.2.4-t02-fail-a`), 7.4.4 ×4
  (ADR 4609), and record 2564's twelve. The rest are rules not built: 5-x ×6, 7.10/8.7 ×4, 7.9 ×3,
  7.20 ×2, 8.2.5.x ×7, 8.8 ×2, and one each of 7.15, 7.16, 7.3, 7.7, 7.21.3.1, 7.21.4.2, 8.10.1,
  8.4.5.3.1. Table 5 found nothing in the corpus either way.
- Left, in order: part 2 8.2.5.x's type rules (8.2.5.12, .20, .25, .26, .29); 7.9/7.10/8.7; 8.8;
  part 2's vertical metrics; `/RC` against `/Contents` (8.9.2.3).

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, pdf-archive and pdf-transform 0;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; the four worker bins 0; nextest `--lib --bins
--tests -j 8` under `xvfb-run -a` 0, 6855 passed, the manifest expecting none; rustdoc 0; `fuzz` 0;
`cargo test -p conformance` 101 on the repair census (an `/F` default and a `?` on a mapped type, each
now marked `not a repair` with its clause), then 0; `state.sh --round 2568 writer`, all of it, 0: the
five corpus walks and the foreign readback with nothing panicked or unexplained, and the PDF/UA walk over
526 inputs, met by both 239, veraPDF alone failing 49, (c) 0 for every operation.
