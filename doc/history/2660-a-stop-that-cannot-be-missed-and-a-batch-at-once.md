# 2660 — A stop that cannot be missed, and a batch at once while a script call waits

2026-12-09, `pdf-viewer-lane5`, branch `round-2660` on `277d25477` (`round-2655`).

- **The CI-only failure (ADR 5485).** CI run 48310462771 failed the confined window's Shift+Escape
  test, "never started the conversion": its log has the conversion begin and write its file inside
  170 ms, so the test's sample of `process_id()` between turns missed all of it. The test now gives the
  converter a worker that never greets (`viewer_host`'s runner tests' own), so the conversion is running
  whenever it looks. Plant: a look that sleeps 3 s while converting fails the old test as CI did, and
  the new one passes. The same race had a product half: a result sent just before the stop was written
  after "nothing is written"; `Converter::collect` now turns it into a stop (test; plant: the guard
  off). Every other `turn_until` of the confined tests waits on a state its test holds.
- **A batch at once (ADR 5486).** The port holds each frame written ahead of the answer it reads,
  whole, with its descriptors, and the worker's reader takes them first; the relay names its answer
  kinds; `handle_all` writes at once unless the batch sets the level. `ask_the_host` holds too, where it
  read the next frame's header as its answer before. Test through the worker: a calculation committed
  inside a batch, and four polled scrolls in one (plant: the relay reads without holding — the batch
  fails). `relay_cost`'s new arm: the batch and four single commands both 0.06 to 0.09 ms at every
  level, `off` included, so no time is claimed; ADR 5447's 0.14 to 0.31 was its hour's load.
- **Ledger**: no row moves; no clause's code changed. No owner audit file edited.
- **Left**: `doc/todo/15`'s item 1, a form's scripts (ADR 2545), was not started.

**Gates.** Over `-p confined-transport -p viewer-confined -p viewer-host -p viewer-gtk`: fmt 0, clippy
`-D warnings --all-targets` 0, `platform-check.sh --lint x86_64-pc-windows-gnu` 0, worker bins 0
(`pdf-sandbox`, `pdf-script-worker --features engine`, `pdf-transform`, `pdf-media-worker`,
`viewer-confined`, `pdf-vfs`); nextest `--lib --bins --tests -j 8` under `xvfb-run -a` of those and the
link's reverse dependents (`pdf-script-worker`, `pdf-transform`, `pdf-media-worker`, `pdf-vfs`,
`pdf-render`, `viewer-ui`) 0, 3311 passed, 44 skipped, no difference against
`expected-failures-current.json`; `cargo test -p viewer-gtk --lib` under `xvfb-run -a` 0 (122 passed);
rustdoc `-D warnings --document-private-items` 0; conformance 0 once this paragraph was written. No
public type changed, so no fuzz check.

**Habit.** A CI failure's log is read for the timestamps of what the test waited on before anything is
widened: here they put the whole conversion inside one sample's gap.
