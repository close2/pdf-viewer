# 6614 — The two panic lints counted before either is turned on

Session 2801. Status: **accepted**; the switch waits on `doc/questions/Q2302`. Context: CLAUDE.md
principle 1; review 2315 findings E16 and E17; A875 (lint-form edits to an owner audit test). Code: the
workspace lint table (`Cargo.toml`), unchanged.

## Context

The workspace lints `unwrap_used`, `expect_used`, `panic` and `arithmetic_side_effects` but not
`clippy::indexing_slicing` or `clippy::unreachable`. The census ran both on a snapshot of `main` at
406108143 in a private target directory, non-test targets first, then every target:

```
cargo clippy --workspace --lib --bins       --message-format=json -- -W clippy::indexing_slicing -W clippy::unreachable
cargo clippy --workspace --all-targets      --message-format=json -- -W clippy::indexing_slicing -W clippy::unreachable
```

A site is one (lint, file, line, column); one seen in the first run is non-test, one seen only in the
second is test code. Every crate with a non-test site, measured 2026-12-11:

| crate | indexing_slicing (non-test) | indexing_slicing (test) | unreachable (non-test) | unreachable (test) |
|---|---:|---:|---:|---:|
| pdf-model | 183 | 1146 | 0 | 1 |
| raster-gpu | 321 | 489 | 3 | 4 |
| pdf-archive-convert | 50 | 448 | 0 | 1 |
| pdf-transform | 71 | 399 | 0 | 1 |
| pdf-font | 156 | 233 | 0 | 0 |
| viewer-host | 27 | 220 | 0 | 1 |
| viewer-core | 14 | 230 | 0 | 3 |
| print-job | 79 | 128 | 0 | 6 |
| render-cpu | 23 | 171 | 0 | 5 |
| pdf-archive | 15 | 163 | 0 | 1 |
| pdf-syntax | 14 | 150 | 0 | 1 |
| render-raster | 1 | 156 | 0 | 0 |
| conformance | 23 | 128 | 0 | 0 |
| pdf-render | 63 | 84 | 0 | 1 |
| pdf-signature | 19 | 107 | 0 | 2 |
| pdf-colour | 53 | 61 | 2 | 0 |
| print-windows | 21 | 70 | 0 | 10 |
| pdf-jpx-write | 47 | 25 | 0 | 0 |
| viewer-ui | 6 | 59 | 0 | 0 |
| pdf-sandbox | 11 | 49 | 0 | 1 |
| pdf-media-worker | 2 | 50 | 0 | 0 |
| pdf-pki | 6 | 44 | 0 | 0 |
| viewer-gtk | 6 | 42 | 0 | 0 |
| xfa-form | 18 | 27 | 0 | 0 |
| viewer-device | 9 | 33 | 0 | 1 |
| render-gpu | 1 | 34 | 0 | 0 |
| pdfref | 13 | 14 | 0 | 0 |
| pdf-spec | 11 | 13 | 1 | 0 |
| quorra-transform | 1 | 24 | 0 | 0 |
| xfa-barcode | 5 | 11 | 0 | 0 |
| pdf-formcalc | 1 | 13 | 0 | 1 |
| pdf-ccitt | 8 | 1 | 0 | 0 |
| raster-scene | 5 | 3 | 0 | 1 |
| confined-transport | 2 | 7 | 0 | 0 |
| safedocs | 2 | 6 | 0 | 0 |
| raster-pages | 5 | 0 | 0 | 0 |
| raster-compare | 2 | 2 | 0 | 0 |
| raster-function-conformance | 2 | 0 | 0 | 0 |
| **total** | **1296** | **5043** | **6** | **45** |

`clippy --explain` states the configuration each lint takes: `indexing_slicing` has
`allow-indexing-slicing-in-tests`; **`unreachable` has none**, and `allow-panic-in-tests` (set in
`clippy.toml`) does not reach it.

## Decision

- **`unreachable` is not turned on this round.** Of its 51 sites, three are non-test and this round
  removed three others (ADR 6613): `pdf-colour`'s `colour/press.rs` and `colour/spots.rs` (a constant
  grid the constructors accept) and `pdf-spec`'s `model.rs` (a pattern the filter above it chose).
  The 45 test sites include five in four owner audit tests — `pdf-model`'s
  `opentype_selection_audit.rs`, `pdf-signature`'s `signature_value_spec_audit.rs` (two),
  `pdf-syntax`'s `lzw_full_table_audit.rs`, `viewer-core`'s `pades_appended_update_spec_audit.rs` —
  which the round rules forbid editing, and the lint has no exemption for tests. Q2302 asks whether the
  lint-form edit A875 allows for a toolchain bump may be made for this switch.
- **`indexing_slicing` is in the thousands and is not started**: 1 296 non-test sites, 5 043 more in
  tests. The options and the recommendation are Q2302's.

## Consequences

- The switch is one round once Q2302 is answered: the lint line in `[workspace.lints.clippy]`, an
  `#[expect(clippy::unreachable, reason = ...)]` naming its invariant at the three non-test sites (or
  the type carrying it, as `pdf-spec`'s filter can), and the test sites as the answer says.
- A count here is the census's on its date; the two commands above are what count it again.
