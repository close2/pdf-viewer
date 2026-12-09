# 2654 — The Windows stack's lint is green, and the page worker delay-loads what it never calls

2026-12-09, `pdf-viewer-lane4`, `round-2654` on `round-2648` (8ca855683, rebased onto `main`
d665de280).

- **CI run 48295750470.** `build (Windows)` was red in its lint, and not by the stack: `main`'s
  0baec8ba5 wrote `std::mem::forget` over the descriptors a script's answer brought
  (`viewer-confined/src/relay.rs`), and off Unix `ReceivedDescriptor` is an uninhabited struct
  with no `Drop`, which `clippy::forget_non_drop` refuses. The loop is now `cfg(unix)`, and off
  Unix the empty vector is dropped, as `confined-transport/src/link.rs` already did. The gnu lint
  catches it (checked on the unfixed file); the round that wrote it did not run that lint.
  `print-windows` was green, and every checkout, `doc/specs` with it, succeeded.
- **The page worker's delay-load** (ADR 5437). `pdf-view-worker` sets `Isolation::InProcess` and
  imported ADR 5349's three libraries uncalled. `viewer-confined`'s build script now delay-loads
  them for that program; the list moved to `windows-sandbox/delay_load.rs`, which both build
  scripts include. On the notebook, release, three readings of 40 starts under
  `Profile::Interpreter`, warm medians (ms): confined 16.59/16.19/15.83 before, 13.61/13.21/13.20
  after; unconfined 13.58/12.69/13.05 before, 11.12/10.76/10.67 after. Imports loaded at start:
  16 before, 13 after, the three under `DelayImport`.
- **`windows-sandbox`'s rustdoc** (ADR 5438). Eleven public "safe face" comments linked their
  private `unsafe` function; each now names it in code quotes. `tools/platform-check.sh --lint`
  documents the crates that are its target's alone, public and private under `-D warnings`:
  `print-windows` and `windows-sandbox` for Windows, `darwin-sandbox` for macOS (clean when tried).
- **`pdf-vfs`'s Windows face** was not reached.
- **On the notebook** (MSVC): clippy `-D warnings --all-targets` of `windows-sandbox print-windows
  viewer-confined` 0; both rustdocs of the Windows two 0; the print worker keeps its three under
  `DelayImport`; `viewer-confined`'s tests in release 96 + 40 + 5 of 141, once the four PDFs they
  open were copied in: the notebook has no `doc/specs`, and a tracked link there is 25 bytes of
  text, which failed 22 of them with "no %PDF- header" (ADR 5429).

**Gates.** Over `windows-sandbox print-windows viewer-confined pdf-sandbox inherited-descriptors`:
fmt 0, clippy 0, the gnu lint with its rustdoc 0, worker bins 0, nextest 404 of 404 (once
`pdf-script-worker` was rebuilt: its stamp covers `relay.rs`, and four script tests read the stale
one as another build), rustdoc of the three 0, conformance 0.

## Left

`ci/round-2654-1`, then the stack's merge (`print-windows` may still need Q2153); `doc/todo/35`'s
last item, `pdf-vfs`'s Windows face (RFC 0003); the transform worker's delay-load, once read.
