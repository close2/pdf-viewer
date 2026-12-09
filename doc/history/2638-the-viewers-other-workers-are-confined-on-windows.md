# 2638 — The viewer's other workers are confined on Windows, and the platform lint reads their tests

2026-12-09, `pdf-viewer-lane4`, branch `round-2638` on `round-2635`. `doc/todo/35` option 1.

- **CI run 48214178139** (`ci/round-2635-1`): every job green but `print-windows`, which failed one
  figure — the second judged start's `hello` at 5.521 ms against CI's band 3.67 .. 5.46 (the first,
  5.446, inside). The two earlier runs read 4.546/4.324 and 4.117/4.066; nothing round 2635 put on
  the worker's start path explains 1.2 ms, and `profile` and `created` did not move. ADR 5223 lets
  only the owner widen a band: Q2138 asks, recommending its rule 3 over all six warm starts. The
  `build (Windows)` job's first `confinement_windows` reading: 7 of 7, every pair held (the
  loopback probe 21 s, a refused connect's timeout).
- **The lint gap** (ADR 5310): `tools/platform-check.sh --lint` ran `--all-targets` over its named
  packages only, and `confined-transport` was a dependency, compiled as a library without its tests,
  so no target ever compiled its Windows test code. The list now names every dependency whose source
  names a platform `cfg`; that found one more, `pdf-model`'s `gwg_output_suite`. `viewer-host`'s
  tests do not compile for Windows at all and stay out, named in the todo.
- **The workers** (ADR 5309): `Host::start_under` names the profile; on Windows the worker is created
  under `pdf-sandbox`'s layers at `ceiling_of(profile)`, in a container of its own
  (`container_for`). Moved: the script worker (`Script`, 96 MiB) and the media worker (`Media`,
  256 MiB). `quorra-transform`'s route names `Interpreter`, but off Unix its worker answers
  `Unsupported` — found by measuring its start. Not moved, their files another round's:
  `pdf-view-worker` and the archiving runner. `quorra`'s first line names the three held.
- **On the notebook** (release): `confinement_windows` 26 of 26 — the decoder's seven, and for each
  of interpreter, script and media a file, the loopback network, a device context, a privilege and a
  commit past its own ceiling refused with the control allowed, and half its ceiling allowed under
  the layers; the script worker's suite 20 of 20 with its greeting and its growth to the job's
  ceiling named, the media worker's 9 of 9 with no shortfall. The start, warm median of 40, two readings,
  confined against unconfined (ms): decoder 13.27/13.08 vs 10.86/10.84, script 13.32/13.06 vs
  11.04/10.60, media 12.56/12.56 vs 10.31/10.39, `pdf-view-worker` 15.84/15.85 vs 12.99/12.88.

**Gates.** Over `confined-transport pdf-sandbox pdf-script-worker pdf-media-worker pdf-transform
pdf-model viewer-ui`: fmt 0, clippy 0, gnu clippy 0, msvc clippy of the four that need no C 0, the
widened gnu lint 0, the platform audit 0, worker bins 0, nextest with `viewer-confined viewer-host
pdf-vfs` 2950 of 2950, rustdoc 0, fuzz 0, conformance 0 after one todo line. The macOS lint
cannot build `alloca`'s C here; CI's `build (macOS)` is its reading of the widened list.

## Left

Q2138's answer and `ci/round-2638-1`; then `doc/todo/35`'s list in order: the page worker, the
archiving runner, `viewer-host`'s Windows tests, the media ring off Linux.
