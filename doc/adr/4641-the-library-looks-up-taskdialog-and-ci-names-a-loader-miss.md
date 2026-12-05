# 4641 — The library looks `TaskDialog` up when it asks, and CI names an import the loader missed

Session 2551. Status: **accepted**. Amends ADR 4542 decisions 2 and 3; ADRs 4586, 4617.

## Context

Main's CI run 47529225830 (`c945b24d8`) failed two Windows jobs at once: the C program of ADR 4617
exited `-1073741511`, `0xC0000139` `STATUS_ENTRYPOINT_NOT_FOUND`, before its first line, and the
published WinUI window never named its document in its title. Both jobs load `viewer_ffi.dll`;
`quorra-print.exe`, the same library linked into a program of its own package, printed the three
fixtures in the same job. The window job was green at `f0b1a246f` and red from `f32dff13c`, whose
push carried `a7daad33c`, the commit that made `print-windows` a dependency of `viewer-ffi`.

`print-windows`' `src/abi/ask.rs` imported `TaskDialog` through `windows`, whose `link!` is a
`raw-dylib` import — a static entry in the importing image's import table — under
`cfg(target_env = "msvc")`. `TaskDialog` is exported by version 6 of `comctl32` alone, which a
process has only where an activation context names it. `build.rs` named it with
`cargo::rustc-link-arg`, which reaches the linked targets of `print-windows`' own package and no
other: `quorra-print.exe` had the manifest; `viewer_ffi.dll`, linked by `viewer-ffi`, had the
import and no manifest, and its hosts (a C program, a .NET window) have none naming version 6.
The loader bound `comctl32` version 5.82, which has no `TaskDialog`. The Windows GNU build of
the same tree (`x86_64-w64-mingw32-objdump -p`) imports nothing from `comctl32`, as its
`MessageBoxW` branch says it should.

## Decision

1. **A library imports no function a manifest provides.** `ask.rs` loads `comctl32` from the system
   directory when it asks (`LoadLibraryExW` with `LOAD_LIBRARY_SEARCH_SYSTEM32`; an activation
   context's redirection applies before any search) and finds `TaskDialog` with
   `GetProcAddress`. Found, the question is a `TaskDialog`; not found, a `MessageBoxW`. The
   choice is the process's, at run time, rather than the target's at compile time, so the GNU and
   MSVC builds are one code path and `quorra-print`'s manifest still makes its question a
   `TaskDialog`. A source test refuses a `use windows::…` of `TaskDialog` or
   `TaskDialogIndirect`, and the unsafe-position test counts the one function-pointer type.
2. **The C step names what the loader did not.** On `0xC0000139` or `0xC0000135` the step builds
   `tools/missing-imports.c` with the same `clang`, beside the program, and runs it on the program
   and `viewer_ffi.dll`: it maps each as an image, walks its import table, loads each named
   library without resolving it and asks it for each function, and prints every library or entry
   point not found. Built without a manifest and run from the program's directory, it searches as
   the program's loader did. It is built without `-Werror`, so a header warning cannot silence it.

## Consequences

Neither the DLL nor the step can link or run on this machine (no MSVC libraries, no Windows); the
fix is argued from the import's form, the build script's scope, the bisection and the GNU import
table, and the next CI run on main is the reading. A host that wants the `TaskDialog` form gives
its own executable the Common-Controls 6 manifest; one that does not gets `MessageBoxW`.
