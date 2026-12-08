# 5053 — `--route gdi` is the raster through GDI, and `ipp` and `raw` stay unbuilt

Session 2606. Status: **accepted**. RFC 0017 sections 3.1, 3.8, 4.2 and 6; ADRs 4527, 4869, 4975.

## Context

RFC 0017 section 6's phase 3 lists `--choose`, `--wait`, the GDI raster transport for `--raster
--route gdi`, `--max-spool` against XGC on v3 queues, and the C ABI. Records 2583 to 2599 built
`--choose` (ADRs 4541, 4974), `--wait` (ADR 4543), the C ABI with its tray, raster and no-fallback
setters (ADRs 4585, 4973, 4997), and `--raster` over XPS (ADRs 4975, 4999). `--route`, `--uri`
and `--pdl` answered status 9 as one option (ADR 4527), because building `auto|xps` alone would
have been half of it.

## Decision

1. **`--route auto|xps|gdi` is read**: `auto` and `xps` are the native XPS package (section 3.8's
   first row), `gdi` the GDI raster transport (ADR 5054). `print_windows::job::Route`,
   `route_named` and `PrintJob::set_route` are the library's, so a C setter can follow.
2. **GDI sends the oracle's raster and nothing else**, as section 3.8's table states it only for
   `--raster --route gdi`. A job asked for `gdi` without `--raster` is status 2 with
   `GDI_IS_A_RASTER`'s sentence, as `--raster --no-fallback` is (ADR 4975): GDI vector (section
   3.2) is not a route this RFC proposes.
3. **`--route ipp` and `--route raw`, `--uri` and `--pdl` stay status 9**, matched as
   `--route=ipp` and `--route=raw` so the option itself is no longer refused whole.
4. **The report says the route**: the text's `route: gdi, …` line, and the JSON report's `route`,
   which was the constant `xps`.

## Consequences

The CI step that showed the unbuilt route with `--route=gdi` now uses `--route=ipp`. No C setter
for the route is added here: the C ABI's `_route` is left to a round that also states the C
spelling of the GDI route's report.
