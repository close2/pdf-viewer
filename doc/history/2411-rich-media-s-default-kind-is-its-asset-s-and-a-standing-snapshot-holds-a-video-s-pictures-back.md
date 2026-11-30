# 2411 — Rich media's default kind is its asset's, and a standing snapshot holds a video's pictures back

Round 2411, a clause round in the worktree `pdf-viewer-lane4`, on main at `dfdfb8c51`: the two items
round 2409 left on ISO 32000-2 13.7. ADRs 4079 and 4080; no question was needed.

- **Y16** (ADR 4079): Table 342's default — "the run time shall determines the scene type by
  referring to the type of asset file specified by the first element in the Instances array" — is
  read from that element's asset (`asset_scene`, by `asset_type`'s type), the first instance's own
  /Subtype only as a stated repair; an instance stating none is of its asset's scene, and elements
  that are not dictionaries are said. Test first, seen failing with the old refusal:
  `rich_media.rs::a_configuration_stating_no_kind_takes_its_first_assets_type`.
- **The pictures** (ADR 4080): the core sends `Associated::snapshot` with the clip (one more byte in
  the confined rendition record); `VideoPlayer::withholds_pictures` keeps the clock taking pictures
  but none is converted, uploaded or placed, and the windows locate the controller bar by the clip's
  rectangle (`Pictures::screen`, the C ABI's `quorra_window_controller`), so the bar is drawn over the
  image. Tests: `video/tests.rs::a_standing_snapshot_holds_the_pictures_back_and_keeps_the_bar`, and
  each window's snapshot test (GTK, Qt, the C ABI window, winit) now asserting no picture over the
  image and the bar shown — all four and the core's seen failing with the core's flag off.
- **Ledger**: 13.7.2.3.3 and 13.7.2.3.5 `partial` -> `implemented`, and with them the aggregates
  13.7, 13.7.2 and 13.7.2.3; `doc/todo/65` keeps no aggregate row.
- **Left**: nothing on 13.7 short of its exclusions (3D artwork, the run time's scripts and state).

**Gates.** Over `-p pdf-model -p viewer-core -p viewer-host -p pdf-media-worker -p conformance -p
viewer-confined -p viewer-ffi -p viewer-gtk -p viewer-qt -p viewer-ui -p viewer-accessibility -p
pdf-transform`: `cargo fmt --check` exit 0; `clippy -D warnings --all-targets` exit 0; `cargo build
-p pdf-sandbox -p pdf-media-worker --bins` exit 0; nextest `--lib --bins --tests` under `xvfb-run
-a`, 7199 run, 7199 passed, against an empty `expected-failures-current.json` (difference none);
rustdoc `-D warnings --document-private-items` of the eight touched crates exit 0; `cd fuzz && cargo
check --bins` exit 0; `cargo test -p conformance --no-fail-fast` exit 0, 488 passed, over the final tree; `tools/state.sh launch` exit 0, 37 figures banded and 0 outside.
