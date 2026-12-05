# 4542 — The question after the dialog is `TaskDialog` under an embedded manifest, and `MessageBoxW` without one

Session 2537. Status: **accepted**. Builds RFC 0017 §4.3's "at `ask` they become a system
`TaskDialog` question after the dialog".

## Decision

1. Under `--choose`, `print_job::job::decide` runs in `Mode::Dialog`, so `ask` — and no level
   stated — returns `Decision::Ask`: one question, every loss sentence in it. Yes prints and exits
   1 with each loss said; No, or a question that could not be put, refuses with status 5.
2. `TaskDialog` lives in version 6 of the common controls, which a process loads only where its
   manifest names them; a program that imports `TaskDialog` without one does not start at all. So
   `build.rs` passes `/MANIFEST:EMBED` and `/MANIFESTDEPENDENCY` (Common-Controls 6.0.0.0) to every
   linked target of the package where the target is Windows and the linker MSVC.
3. A build by another linker (`x86_64-pc-windows-gnu`) has no manifest, and asks with `MessageBoxW`
   (`MB_YESNO | MB_ICONWARNING`), which every `user32` has; `cfg(target_env = "msvc")` chooses.
   Both are system windows with no owner, still not ours.

## Consequences

`cargo check` for MSVC and clippy for both targets compile both forms here; neither links here, and
whether the embedded manifest loads version 6 is the first MSVC run's to show.
