# 4525 — `print-windows` is the one printing crate with `unsafe`, through Microsoft's `windows` crate

Session 2534. Status: **accepted**. Builds RFC 0017 §4.1's `print-windows`; widens the list in
`crates/viewer-qt/tests/unsafe_position.rs` by one name (A979's form: an ADR, then the name).

## Context

Windows' print system — `winspool`'s `EnumPrinters`, `GetDefaultPrinter`, `OpenPrinter`,
`DocumentProperties`, `GetPrinterDriver`; COM; the XPS object model; the Print Document Package
API — is reached only through foreign calls, each `unsafe` in Rust. Principle 3 forbids `unsafe` in
any crate that touches PDF bytes, and `doc/todo/30` reserves the permission to crates that touch
messages.

## Decision

1. **The dependency is `windows` 0.62.2**, Microsoft's own bindings (`microsoft/windows-rs`), under
   "MIT OR Apache-2.0" — Apache-2.0 is this project's licence, so nothing new is owed to a
   release. It is the version the lock already holds for `wgpu-hal`, `gpu-allocator` and `cpal`,
   so no second copy is compiled. It is a `[target.'cfg(windows)'.dependencies]` entry: off
   Windows it is not even resolved for a build. Features: `Win32_Foundation`, `Win32_Graphics_Gdi`
   (`DEVMODEW`), `Win32_Graphics_Printing`, `Win32_Storage_Packaging_Opc` (part names),
   `Win32_Storage_Xps`, `Win32_Storage_Xps_Printing`, `Win32_System_Com` and
   `Win32_System_Com_StructuredStorage` (`CreateStreamOnHGlobal`) — the calls `src/abi.rs` makes,
   and no others.
2. **Not `windows-sys`.** `windows-sys` is functions and structs only; it carries no COM interfaces,
   and the XPS object model and the Print Document Package API *are* COM interfaces. With it, every
   vtable, every `AddRef`/`Release` and every `QueryInterface` would be hand-written `unsafe` in
   this tree — the code the `windows` crate generates from Microsoft's metadata and releases
   through `Drop`. Fewer hand-written `unsafe` lines is the measure this decision answers to.
3. **Position.** The library root `#![deny(unsafe_code)]` and lifts it once, on `mod abi`, compiled
   for Windows alone. In `src/abi.rs`: one `#![allow(unsafe_op_in_unsafe_fn)]` (as `viewer-ffi`'s
   `abi` argues), ten `unsafe fn` and four `unsafe` blocks, one in each of the four safe
   functions that are the crate's way in, each under a `// SAFETY:` comment.
   `tests/unsafe_position.rs` counts those, checks the root's one lift, checks that the executable
   `#![forbid(unsafe_code)]`, and checks that no library module names `viewer_core`, `pdf_model`,
   `pdf_syntax` or `pdf_render`.
4. **No PDF byte crosses.** The library's signatures take a package `print-job` wrote, a ticket's
   markup, a printer's and a job's name (RFC 0017 §4.1). The executable in `src/bin/` reads the
   document through `viewer-core` and forbids `unsafe`.
5. **Off Windows it is a stub.** Each call answers `Error::NotWindows`, so the workspace builds,
   lints and tests on every system; `--dry-run` works everywhere.

## Consequences

The sixth crate in the tree to lift the denial. Here it is checked with
`cargo check --target x86_64-pc-windows-msvc -p print-windows --all-targets` and clippy for
`x86_64-pc-windows-gnu`; it runs only in CI's `windows-latest` job (ADR 4528), since this VM has no
Wine (RFC 0017 §4.5).
