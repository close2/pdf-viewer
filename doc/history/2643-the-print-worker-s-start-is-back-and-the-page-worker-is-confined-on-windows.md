# 2643 — The print worker's start is back, and the page worker is confined on Windows

2026-12-09, `pdf-viewer-lane4`, branch `round-2643` on `round-2638` rebased onto `main` (48148418c).
A2138 (measure, then widen), then `doc/todo/35` option 1.

- **The measurement** (A2138, ADR 5349). On the notebook, release, `quorra-print-worker` built from
  the commit before round 2635 (`a`) and from this tree (`b`), each copy granted by `--install`,
  alternated over 40 warm dry runs a reading: `hello` median 6.22, 6.25, 6.10 ms for `a` against
  8.61, 8.68, 8.56 for `b`, `profile` and `created` unmoved. The worker grew 19 246 592 to
  20 245 504 bytes, but the cost is its imports: round 2635 linked `pdf-sandbox`'s decoder start
  into it, and with that `userenv.dll`, `combase.dll` and `oleaut32.dll`, which the worker never
  calls and the loader maps before its `hello`.
- **Avoided at no loss**: `print-windows`' build script delay-loads the three for the worker alone
  (MSVC's `/DELAYLOAD`). Built so (`c`), `hello` reads 6.30 and 6.18 beside `a`'s 6.25 and 6.10;
  its report names every layer, and it prints `dct.pdf` with its image. No band moves; CI's row
  gains the reading, and `ci/round-2643-1` is asked for to confirm it on the runner.
- **The page worker** (ADR 5350): `viewer-confined` starts `pdf-view-worker` with
  `Host::start_under(.., Profile::Interpreter, ..)`; a Windows test asserts every layer and the
  4 GiB ceiling. **The archiving runner** starts `quorra-transform-worker` the same way; that worker
  still answers `Unsupported` off Unix, so the runner gets no Windows test.
- **`viewer-host`'s tests compile for Windows** and `tools/platform-check.sh` names it:
  `audio_in_use.rs` (ALSA, a named pipe) is `cfg(unix)`, so are the runner's tests (shell-script
  workers), inside their `cfg(test)` module, and one portal helper; `pdf-sandbox` moves from a
  development to a normal dependency, already in the tree.
- **On the notebook** (release): `confinement_windows` 26 of 26; the page worker's greeting test 1
  of 1. Starts, warm median of 39, two readings, confined against unconfined (ms):
  `pdf-view-worker` 16.21/15.64 vs 13.42/12.92, `quorra-transform-worker` 10.93/10.91 vs 8.93/8.86.

**Gates.** Over `viewer-confined viewer-host print-windows`: fmt 0, clippy 0, gnu clippy 0, the gnu
lint with `viewer-host` 0, worker bins 0, nextest 858 of 858, rustdoc 0, msvc clippy of the three on
the notebook 0 (`ring`'s C does not build here), conformance 0 once A2138's header used the
README's words: `complete`, transcribed by the round, `Owes: none`.

## Left

`ci/round-2643-1`'s `print-windows` reading, then the stack's merge; `doc/todo/35`: the media
ring off Linux, the transform worker's Windows half (and with it the runner's tests), `pdf-vfs`.
