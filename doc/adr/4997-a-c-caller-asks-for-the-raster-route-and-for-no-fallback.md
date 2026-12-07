# 4997 — A C caller asks for the raster route and for no fallback, and the two together are refused

Session 2599. Status: **accepted**. RFC 0017 sections 3.8, 4.1 and 4.2; ADRs 4586, 4710, 4903, 4975.

## Context

`quorra-print` takes `--raster` (ADR 4975) and `--no-fallback` (ADR 4710), and
`print_windows::job::PrintJob` has `set_raster` and `set_no_fallback`; `viewer-ffi`'s
`quorra_print_job_*` had neither, so a C or C# host could not ask for either. ADR 4975 left both to
"the round that takes the transports into the ABI"; the transports are still unbuilt, and the two
settings do not wait on them: each is a yes or no the job already reads.

## Decision

1. **Two entry points, each a `bool`**, as `set_jpeg_passthrough`, `set_native_colour` and
   `set_interactive` are: `quorra_print_job_set_no_fallback(job, refuse)` and
   `quorra_print_job_set_raster(job, raster)`. Each has two states — the option given or not — so
   a word (ADR 4903's form for settings of three or more) would add nothing.
2. **The contradiction is the job's, not the setter's.** Each setter takes its value whatever the
   other holds, and `quorra_print_job_prepare` stops at `QUORRA_PRINT_USAGE` with
   `RASTER_REFUSES_NOTHING` in the report, as the library and the executable already refuse it. A
   setter that refused would make the order of two calls decide which one a caller meets.
3. **`QUORRA_ABI_VERSION` stays 2**: neither function passes a struct by value (`layouts.rs`'
   rule). The entry points rise from 453 to 455 and the `unsafe` signatures from 435 to 437.

## Consequences

The header declares both beside `set_package_only`; the C# interop (`Native.Printing.cs`) declares
both with `[MarshalAs(UnmanagedType.U1)]`. `c/print_a_job.c` runs a raster job (status 0, the
report naming the page's raster as asked), a no-fallback job on a page XPS holds whole (status 0),
the two together (status 2 at the stopped stage, the sentence in the report), and both setters with
a null job (`QUORRA_NULL_ARGUMENT`); `a_c_program_drives_the_abi.rs` reads each line.
