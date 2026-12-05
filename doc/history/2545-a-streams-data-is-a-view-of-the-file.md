# 2545 — A stream's data is a view of the file, and a busy host is asked again at growing waits

2026-12-05, worktree `pdf-viewer-lane5` on main at `f0b1a246f`. ADRs 4593, 4594. Review 2498's F2,
after record 2518: the stream view (N12), then one `viewer-gtk` leftover. B01 was not started.

- **N12** (ADR 4593). `Stream::data` is a `pdf_syntax::SharedBytes`, a range of the file's buffer
  where the file is held in memory. On disk it is a range of the file read whole, once a file has
  copied more stream data out of windows than its own length. The decoded-stream memo and
  `NestedContent::identity` key on the view. A diagnostic-driven fixer changed 49 files in six
  crates mechanically. One audit test, `objects_7_3_spec_audit.rs`, changed one construction line,
  and what it asserts is unchanged. The witnesses are `hostile_shapes.rs`'s `overlapping_streams_*`:
  2 048 headers inside one payload with no `endstream`, under a counted 16 MiB ceiling. On main's
  source both die at the ceiling. Here the peak is 0.63 MB in memory and 2.48 MB on disk.
- **`pages::bind`** (ADR 4594). The host answers `Row`, `Busy` or `Gone`. A busy host is asked again
  on idle once, then at 16 ms doubling to 1 s. A gone host is not asked again. Two unit tests.

**Measured.** `state.sh launch`, before and after: 49 banded, 0 outside. The five-page open went
from 1934.8 to 1936.4 thousand instructions, its first frame from 9788.3 to 9794.1, and its live
heap from 0.215 to 0.216 MiB. The turn walk on main: 27 judged, 2 outside. On the first build: 12
judged, 3 outside. `ContentStreamNoCycleType3insideType3.pdf`'s turn took 3046.9 ms (band to 2967.6)
and its step 1118.1 (to 1083.9), and `issue14415.pdf`'s seventh 39.2 (to 37.9). Six of that file's
eight streams have no filter, and each glyph's decode copied its stream out of the view.
`Document::unfiltered` now memoises that copy, and hands a whole shared slice out as it is.
After it: 36 judged, 0 outside; that page's turn 2668.5 ms and step 1012.1, `issue14415.pdf`'s seventh 33.6.

**Not built, in order**: B01's names as parent links (A1744). The table's consumers are about 100
sites in six crates, 22 of which pass the map on whole, so it is a round of its own; the design
is in the handover. Then `Decoded::data` as `SharedBytes` (about 365 sites).

**Trap.** A walk queued behind the clock lock builds from the worktree when the lock comes, as
much as an hour later. An edit made while it waits is measured as main, so the baseline's source
was held clean. The edit was built in a copy of the tree under `scratchpad/`, with a private
target directory, until the walk had compiled `pdf-syntax`. No ledger row moved: §7.3.8 and its
two subclauses were already `implemented`. No question.

**Gates.** fmt and clippy `-D warnings --all-targets` (six crates), the workspace check, the
worker bins, rustdoc of `pdf-model` and `viewer-gtk`, and `fuzz`'s check all exit 0; launch exit
0. After the memo: nextest `--workspace --lib --bins --tests` under `xvfb-run -a`, 12 694 run, 12 692
passed, and 2 failed (this record's length and a `// not a repair:` marker); both were fixed before
`conformance` ran, which exits 0. rustdoc of `pdf-syntax` exits 0, and the turn walk exits 0.
