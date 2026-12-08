# 2610 — A GDI-printed page is read where each strip is whole pixels, and every print check reports

2026-12-08, worktree `pdf-viewer-lane6` on `main` at `bb83d0d62`. ISO 32000-2 §10.7.4; RFC 0017
sections 3.8 and 4.4; ADRs 4725, 5054, 5079, 5081.

- **The soft-masks row (ADR 5085)**: run 48080935706's artifact holds the printed PDF. The driver
  re-encoded each `BI_PNG` strip as `DCTDecode` (104 placements of 11 JPEGs, 5100 by 64), which
  costs little: `mutool`'s drawing of it scores 0.99942. Ours scored 0.768 because each strip
  meets the next 0.68 into a 72-dpi pixel row, and this tree draws an image's edge at its coverage
  (§10.7.4's departure (1)), so the paper shows through a row every 7.68 pixels. §10.7.4's own
  image rule (pixel centres) has no such seam.
- **The fix**: `printed_check --strips DPI` reads both pages at the coarsest resolution at or above
  72 dpi where a `STRIP_ROWS` strip is whole pixels (75 dpi at 600), sized in integers; CI passes
  the report's `resolution:`. Soft-masks 0.99918, vector-page 0.99970 on the CI files. `SIMILAR`
  is unchanged and Q2108 is not written.
- **Step independence (ADR 5086)**: the fixtures and confinement steps record each failure
  (`Fail`) and throw at their end naming all; the check steps run on `!cancelled()` and a green
  build. Confinement and the C step had been skipped on every run since 2609.
- **Confinement on CI**: not read; no run has reached the step. `--confined` stays opt-in (ADR
  5081). `doc/todo/35` item 1 notes the step now runs.
- **Ledger**: no row moves; the check reads around departure (1), which the §10.7.4 row prices.
- **Not on this VM**: PowerShell (no `pwsh`); the step's script is read, and its YAML parsed.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` over print-job and print-windows 0 at the
second run (`too_many_lines`, two products); platform-check `--lint x86_64-pc-windows-gnu` 0; msvc
clippy 0; bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of print-job,
print-windows and pdf-sandbox: 382 of 382, no audit difference; rustdoc 0; `cargo test -p
conformance` 0 at the second run (this record's gates paragraph).
