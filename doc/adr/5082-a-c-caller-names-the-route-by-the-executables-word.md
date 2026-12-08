# 5082 — A C caller names the route by the executable's word

Session 2609. Status: **accepted and built** (`quorra_print_job_set_route`). RFC 0017 sections 3.8
and 4.2; ADRs 4903, 4997, 5053; record 2606's first item left.

## Decision

1. **`quorra_print_job_set_route(job, route)`** takes `--route`'s words through the executable's own
   `route_named`: `auto` or `xps`, and `gdi`; null gives the route back to `auto`. `gdi` without
   `quorra_print_job_set_raster` is the job's own refusal at prepare, `QUORRA_PRINT_USAGE`, as the
   executable refuses `--route gdi` alone.
2. **`ipp` and `raw` are `QUORRA_OUT_OF_RANGE`**, like every word the job does not take, and leave
   the route unchanged: a setter has no status 9 to answer, and taking the word would print by a
   route other than the one asked for.

## Consequences

ADR 4903's counts, restated: both rise by one — `viewer-ffi`'s `unsafe_position.rs` to 457
`#[unsafe(no_mangle)]` and 439 signatures (435 entry points and four helpers), and
`header_and_library_agree.rs` to 457 exported names; the header declares
it and `Quorra.Interop` imports it (`header_and_interop_agree.rs`); `c/print_a_job.c` sets `gdi`
with the raster (status 0, the report's route line), `gdi` alone (status 2, the refusal), `ipp`
(`QUORRA_OUT_OF_RANGE`) and a null job (`QUORRA_NULL_ARGUMENT`).
