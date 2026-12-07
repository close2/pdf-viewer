# 2587 — The deny job takes serde_json 1.0.157, and a printed page is drawn in its cell

2026-12-07, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2581, 2584 and 2583.
ISO 32000-2 §12.5.6.22, Tables 193 and 194; RFC 0017 sections 4.1 to 4.3.

- **Premise that did not hold**: the brief read CI's red `deny` job as the toolchain line
  ("override toolchain '1.100.0-…-musl' is not installed"). The green run's log prints the same
  line: it is rustup reporting the pin before installing it. The two logs differ in the last line,
  `advisories FAILED`: RUSTSEC-2026-0649 and -0650 against `serde_json` 1.0.151, both "Upgrade to
  >=1.0.157". Both lockfiles moved by `cargo update -p serde_json` (nothing else moved); local
  `cargo deny --all-features check` is `advisories ok, bans ok, licenses ok, sources ok`. `ci.yml`
  says beside the job where its verdict is (ADR 4901).
- **FixedPrint in the cell, and fallbacks at the page's resolution (ADR 4902)**: the job now asks
  `Query::PrintSize` for each page, arranges first, and sends each page's cell
  (`print_job::sheet::Placement::media_in_page_space`, moved out of `viewer_host::printing::placed`
  so both use one function) as `Printing::Paper` before drawing it, at the job's scale times the
  page's. Tests read the package: the watermark's corner on A4 actual and two-up `fit` from Table
  194's `/H`/`/V`, and a region's PNG width two-up against actual size. Planted out, both failed
  with the MediaBox numbers (277.638 for 238.110) and 836 pixels for about 446.
- **C ABI (ADR 4903)**: `quorra_print_job_set_scale`, `_set_n_up`, `_set_collate`, `_set_tray`,
  each the executable's own words read by one parser in `print_windows::job` that the executable
  now calls too; `set_paper(job, "auto")` is `--paper=auto`. Header, C# interop, both counts
  (447 to 451, 428 to 432), and the C drive refusing a wrong word for each and running two-up and
  own-paper jobs, read back from the report.
- **Ledger**: 12.5.6.22 stays `implemented`, with the job's code and the new test listed.
- **Left**: `--tray NAME` for a printer's own bins (`PrintCapabilities`); a pixel check of a
  two-up sheet on Windows; `--raster`, `--route`, `--uri`, `--pdl` (transports not built).

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 (third run: `vec_box` on the drawn pages,
a case-sensitive `.png`) over print-job, print-windows, viewer-host, viewer-ffi and viewer-host's
reverse dependents; `tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; pdf-sandbox,
pdf-media-worker and pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a`
over those nine crates 0, 1460 passed, the manifest expecting none; rustdoc 0; `fuzz` 0;
`cargo test -p conformance` 0 at the first run.
