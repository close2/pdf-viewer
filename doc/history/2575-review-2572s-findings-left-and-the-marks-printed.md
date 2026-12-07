# 2575 — Review 2572's findings left, and the marks clause 18 draws otherwise printed

2026-12-07, `pdf-viewer-lane5` on main at `24212c55f`. Review 2572's findings 6 to 11 of `print-job`'s
XPS writer, each read against its ECMA-388 clause before code, and a Windows fixture for findings 1 to 3.

- **The review**: `doc/reviews/2575-review-2572s-findings-left-read-again.md` restates the rows that
  moved; review 2572 stays as written. Two readings changed: Table 18–1's dash-gap row says "No preset
  limit" (the 1 000 was the next row's), and \[S10.17] binds a core properties part's content.
- **Fixed, each test failing first** (`tests/rendering_rules.rs`, `tests/package_parts.rs`):
  6. a dash past ±10¹² in thicknesses is `PastTheLimits` (ADR 4805);
  7. one empty `PrintTicket`, related by the document and each page without its own ticket (ADR 4806);
  8. every `FixedPage` states `ContentBox`, its content clip within the page (ADR 4807);
  10. no geometry states a segment of no length (`markup::path_data`, ADR 4809);
  11. fonts and images under `/Documents/1/Resources/` (\[S2.27]); `.odttf` on CFF is \[O2.22]'s
      arbitrary extension, not a departure (ADR 4811).
- **Not reached**: 9, no core properties part, and the job is given no metadata (ADR 4808).
- **Windows**: `rendering-rules.pdf` joins CI's `print-windows` loop; `printed_rules` reads its six
  marks at 600 dpi on the original and the print — the zero-height rule's ink, the butt and square
  caps' paper, the round cap's dot, both mitred corners (ADR 4810). On Linux the original holds all
  six and a stand-in drawn by clause 18's rules fails four; `quorra_print.rs` reads them on the dry
  run's read-back. The orchestrator pushes `ci/round-2575-1`.
- **Ledger**: no row moves (ECMA-388 is not ledgered).

**Gates.** Over `print-job print-windows viewer-core viewer-ffi viewer-confined`: fmt 0, clippy
`-D warnings --all-targets` 0 (after shortening `write` and a test helper); `platform-check.sh --lint
x86_64-pc-windows-gnu` 0; `pdf-sandbox pdf-media-worker pdf-transform --bins` 0; nextest `-j 8 --lib
--bins --tests` 1 189 of 1 189, and `print-job print-windows` again after the last edit 150 of 150
(manifest: none); rustdoc private of `print-job print-windows` 0; `fuzz` not owed (no public type
changed); conformance 0 (its records test after this paragraph was written).
