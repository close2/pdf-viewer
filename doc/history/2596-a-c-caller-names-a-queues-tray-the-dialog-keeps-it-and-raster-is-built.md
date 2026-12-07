# 2596 — A C caller names a queue's own tray, the dialog keeps the tray asked for, and `--raster` is built

2026-12-07, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2587 to 2593.
RFC 0017 sections 3.8, 4.1 to 4.3; ADRs 4541, 4903, 4949.

- **The C ABI's tray (ADR 4973)**: `quorra_print_job_set_tray` reads its word with `tray_asked`, as
  `--tray` does, so any word past the five is a queue's own tray, answered when the job is prepared
  (2 not offered, 7 unreadable); only a blank word is `QUORRA_OUT_OF_RANGE`.
  `quorra_print_job_trays` lists the job's queue's trays, one a line (label, option, feature), each
  option once, or status 7 with the reason. Entry points 452, signatures 434;
  `QUORRA_ABI_VERSION` stays 2, no struct passes by value. The C program refuses a blank tray, lists
  the trays and runs `drawer`: 7 here, 2 on the Windows queue.
- **`--choose` with a tray (ADR 4974)**: carried in, not refused. Microsoft's `DEVMODEW` page gives
  `dmDefaultSource` only `DMBIN_` numbers and `DC_BINS`; the Print Schema states none for any bin, so
  the driver converts a ticket stating the bin (`PTConvertPrintTicketToDevMode`, job scope, user
  default) into the `DEVMODE` the dialog opens on, the seed over it, `DocumentPropertiesW` validating.
  The bin is looked up first as a silent job's is; the package's ticket states no tray under the
  dialog, whose paper source the reader may change.
- **`--raster` (ADR 4975)**: every page the writer's whole-page region, `Construct::Asked`, in its
  cell; `--raster --no-fallback` is status 2; check 3's text half says it read nothing; the plan's
  line says raster. One image a page, not bands (priced in the ADR). No C setter, as
  `--no-fallback` has none.
- **Untouched**: `--route`, `--uri`, `--pdl` stay status 9: each names a transport (GDI, IPP, raw)
  not built, and building `--route auto|xps` alone would be half.
- **Ledger**: 12.2 stays `departed`; no clause names a tray or a raster job.
- **Left**: the C ABI's `--raster` and `--no-fallback`; `--route gdi` (phase 3), `--route ipp
  --uri`, `--route raw --pdl`; bands for a page the whole-page raster cannot hold. The Windows CI
  step that showed `--raster` as status 9 must name `--route=gdi` (in the report).

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over print-job, print-windows, viewer-host,
viewer-ffi, viewer-core, viewer-confined, viewer-gtk, viewer-qt and viewer-ui;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0 (second run: two `unused_qualifications`);
msvc clippy of print-job and print-windows 0; pdf-sandbox, pdf-media-worker and pdf-transform bins 0;
nextest `--lib --bins --tests -j 8` under `xvfb-run -a` over the nine 2177 of 2178, the one
`each_status_is_rfc_0017s`, which named `--raster` as unbuilt, then print-windows 75 of 75, the
manifest expecting none; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 0 at the second run.
