# 2551 — The C program loads on Windows, and the PDF/UA check reads table and list nesting

2026-12-05, worktree `pdf-viewer-lane4` on main at `9372afb63`. CI run 47529225830; record 2547's 2.

- **The missing entry point was `comctl32!TaskDialog` (ADR 4641).** The C program exited
  `0xC0000139` before its first line, and the WinUI window job, green at `f0b1a246f`, failed from
  `f32dff13c` with an empty title: both load `viewer_ffi.dll`, which `a7daad33c` linked with
  `print-windows`. Under MSVC `src/abi/ask.rs` imported `TaskDialog` through `windows`' `raw-dylib`
  `link!`, a static import of a function only `comctl32` version 6 exports, and `build.rs`'s
  Common-Controls manifest reaches `print-windows`' own targets (`quorra-print.exe`, which printed
  in the same job) and not `viewer-ffi`'s. `ask.rs` now loads `comctl32` from the system directory
  and asks `GetProcAddress` for `TaskDialog`, falling back to `MessageBoxW` — one path for both
  targets. The GNU DLL's import table (`x86_64-w64-mingw32-objdump -p`) names no `comctl32`; a
  source test refuses a `use windows::…` of either version-6 dialog.
- **The step names a future miss**: on `0xC0000139` or `0xC0000135` it builds
  `tools/missing-imports.c` beside the program and prints each library or entry point of the
  program's and the DLL's import tables not found. It compiles under `-Wall -Wextra -Werror` with
  mingw `gcc` and `clang`. **Not run on Windows**: the next CI run on main is the reading.
- **ISO 32000-1 14.8.4's nesting, part 1 (ADR 4642)**, `pdfua::nesting`, rule by rule against its
  Tables 333, 336 and 337: tables' two forms, row groups, rows and cells, list items and bodies,
  `TOC` and `TOCI` checked; an `L`'s children are a "should" and are not; a `Caption` in a `TOC`,
  which Table 333 does not name, is refused where veraPDF admits it first; `TOCI`'s children are
  read, which veraPDF does not. Five tests of hand-built trees, every breach among them.
- **The 162**: over the PDF/UA samples, 25 leave the list (7.2-3 to -14, -16 to -18, -20,
  -26 to -28, -36 to -39); two `pass` inputs (`7.2-t26-pass-a`, `7.2-t27-pass-a`, a `Caption`
  first in a `TOC`) become disagreements taken to the clause — read by a probe of `pdfua::check`
  against walk 2547's veraPDF verdicts. The walk queued 79 minutes behind clock runs and was
  stopped: a kept writer output the stricter check refuses (a split `THead`) is unmeasured.
- Left, in order: the walk; 7.2-41 to -43 and 7.2-15 (spans, intersections); fonts' dictionary
  rules for the check; dates written `+0100`; the window job's start step names no loader miss.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over pdf-model, print-windows and viewer-ffi 0;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; clippy `print-windows --all-targets` for
`x86_64-pc-windows-gnu` 0 and `-msvc` 0 (`viewer-ffi` for MSVC stops in `ring`'s build script here,
which wants MSVC's compiler); the GNU release DLL and `quorra-print` 0; the four worker bins 0;
nextest `--lib --bins --tests -j 8` of pdf-model, pdf-transform, pdf-archive, viewer-core,
viewer-host, print-windows and viewer-ffi under `xvfb-run -a` 0, 6836 passed, the manifest
expecting none; rustdoc 0; `fuzz` 0; `cargo test -p conformance --no-fail-fast` 0 after `git add
-N`, its first run failing only on this record's unwritten Gates paragraph; the walk not run.
