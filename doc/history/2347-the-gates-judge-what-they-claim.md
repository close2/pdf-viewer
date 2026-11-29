# 2347 — The gates judge what they claim

The round fixed findings of review 2346, in the worktree `pdf-viewer-audit`, on main at
`44731a9ec`.

- **Main's red workspace tests.** `xvfb-run -a cargo nextest run --workspace --no-fail-fast
  --retries 1 --test-threads 8` passed all 11 752 tests (95 skipped), with none flaky, at a load
  average near 100. The four or five failures the train saw from 2026-11-25 to 2026-11-27 do not
  reproduce on this head. Their names are in no log, because the train's filter dropped the
  `TRY n FAIL` lines until review 2346's Q04 fix.
- **Q05** (ADR 3960). `assign` refuses a key a row has already stated. The two missing
  `[[document]]` headers are restored. The ignored gate reads 79 rows, 73 checked, and the two
  rows that had been dropped (4605499.pdf, 7311536.pdf p9) are in band.
- **Q03** (ADR 3958). In `turn_path`, a run that judged none of its banded figures, and in
  `launch_path`, a clocked run that judged none of its clock figures, prints `NOT JUDGED` and
  exits 3. `tools/state.sh` names the 3 on the section's own line. It exits 3 only when nothing
  else failed.
- **Q01** (ADR 3957). The figure was measured first: six runs × nine interleaved children × six
  rows. The run-level device median is replaced. Each memory child brings its device up first,
  and the figure is the median of nine children's allocations beyond their own devices. Its
  spread over the six runs is 0.29 to 0.86 MiB, against 0.49 to 7.93 for the old figure. The bands
  are unchanged.
- **Q02** (ADR 3959). The load ceiling counts the physical cores in the process's affinity mask,
  never more than `available_parallelism`. On this VM that is 32, not 48.

**Gates.** fmt 0. clippy `-D warnings --all-targets` over `-p viewer-ui -p render-raster -p
conformance -p pdf-model` 0. nextest `--lib --bins --tests` of the same four crates: 4 050 of 4 051
on the first run. The one failure was this round's ADR 3957, which named an outside path. It was
fixed, and `cargo test -p conformance --no-fail-fast` passed after it. rustdoc 0. The fixed-documents
gate 0. `tools/state.sh --round 2347 launch turn` 0. Launch: 37 figures banded, 0 outside, and
every memory figure is now the median of nine. Turn: 33 banded, 33 judged, 0 outside, under a load
ceiling of 32.
