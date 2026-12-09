# 2665 — The Windows lint reads the workspace, and the Windows job runs the confined workers

2026-12-09, `pdf-viewer-lane4`, `round-2665` on `round-2659` (b76890b2f).

- **The lint** (ADR 5525). The brief's gap was closed by round 2638: `tools/platform-check.sh` has
  read `pdf-model`'s tests on Windows since ADR 5310, and `gwg_output_suite`'s `PLACES` is
  `cfg(unix)`. What stayed open was the hand-kept list. A whole-workspace gnu clippy
  `--all-targets --keep-going -D warnings` found every member clean but `conformance` (three suites
  call `std::os::unix`), `pdf-fuse` (FUSE), `viewer-gtk` and `viewer-qt` (toolkits); so on Windows
  the lint now reads every member but those four, named in the script. Nothing to fix.
- **CI's Windows job** (ADR 5526) sets `core.symlinks`, checks the specifications out with
  `SPECS_DEPLOY_KEY`, turns `Client-ProjFS` on with `-NoRestart`, and runs `viewer-confined`'s,
  `pdf-transform`'s and `pdf-vfs`'s `confined`, `pdf-media-worker`'s `video` and `pdf-projfs`'s
  `projected` and `provider` in one `cargo test --no-fail-fast`. Whether the feature turns on
  without a restart on the hosted image is the first run's to say; not dispatched in this round.
- **The media worker** (ADR 5527): no delay-load. Three readings of 40 starts under
  `Profile::Media`, release, warm medians confined 12.50/12.19/12.38 ms before and 12.45/12.34/12.09
  after; both programs import the same twelve entries and none of the three libraries.
- **On the notebook** (MSVC, debug, the CI step's own command, every specification PDF copied in):
  `viewer-confined` 40, `pdf-vfs` 8, `pdf-transform` 3, `video` 22 (2 ignored), `projected` 4,
  `provider` 8, all passing. With four PDFs copied, `pdf-vfs`'s two-image test failed on the
  tagging guide's 40-byte link text: the job's link check is why it is there. The new MSVC lint 0.

**Gates.** No crate's source changed, so no fmt, clippy, nextest or rustdoc of a crate is owed.
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0 (359 s, load above 100);
`platform-check-audit.py` 0; the notebook's MSVC lint 0 and its tests 85 of 85; conformance 0
after `git add -N`.

## Left

`ci/round-2665-1` (the Windows job's new steps and the lint's cost in CI minutes); Q2160;
`pdf-script-worker`'s imports, unread.
