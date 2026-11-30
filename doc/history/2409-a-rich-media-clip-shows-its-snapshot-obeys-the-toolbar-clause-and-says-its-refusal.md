# 2409 — A rich media clip shows its snapshot, obeys 13.7's toolbar, and says when it is refused

Round 2409, a clause round in the worktree `pdf-viewer-lane4`, on main at `52d4b118a`: review 2391's
fix group G3 less Y16 (Y03, Y06, Y07, Y08). ADRs 4071 to 4074; no question was needed (Q1388 was
answered as A1388).

- **Y03** (ADR 4071): the snapshot is artwork, so Table 338's opaque background a clip plays over is
  painted under it (`content/annotations.rs`). Test first, seen failing on the black background:
  `rich_media_snapshot.rs::the_snapshot_stands_above_the_opaque_background_the_clip_plays_over`.
  The windows' players still paint a video's pictures over the image; 13.7.2.3.5 is `partial` on it.
- **Y07** (ADR 4072, superseding ADR 3866 decision 3, on A1388): §13.7.2.2.5 gives `/Toolbar`
  effect only for 3D, so a stated value is said as set aside and a video always shows its bar
  (`Presentation::toolbar` is now `Option<bool>`). Test renamed `..._and_a_video_always_has_its_bar`.
- **Y08** (ADR 4073): `raised` says a PO or PV refusal with the condition named, and the settings'
  notes; nothing is handed over. Test: `rich_media_activation.rs::a_refused_configuration_activated_by_its_page_is_said`.
- **Y06** (ADR 4074): 13.7.2.3.1 and 13.7.2.3.2 state what the code does; 13.7.2.3.3 (its /Subtype
  default, Y16) and 13.7.2.3.5 go to `partial`, 13.7, 13.7.2 and 13.7.2.3 with them as aggregates,
  mapped in `doc/todo/65`. Gate: `ledger_notes.rs::the_rich_media_rows_state_what_the_players_do`,
  seen failing on the old ledger.
- **Left**, in order: Y16 (Table 342's default from the first asset's type, which closes
  13.7.2.3.3); the hosts withholding a video's pictures while a snapshot stands (13.7.2.3.5).

**Gates.** `cargo fmt --check` exit 0 and `clippy -D warnings --all-targets` exit 0 over `-p pdf-model
-p viewer-core -p pdf-media-worker -p conformance`; `cargo build -p pdf-sandbox --bins` exit 0;
nextest `--lib --bins --tests` of those and `viewer-host`, `viewer-confined`, `viewer-ffi` under
`xvfb-run -a`: 5292 run, 5291 passed, the one failure (the frontier map placing two leaves as
aggregates) fixed and passing alone, against an empty `expected-failures-current.json`; rustdoc
`-D warnings --document-private-items` of the three crates exit 0; `cd fuzz && cargo check --bins`
exit 0; `cargo test -p conformance --no-fail-fast` exit 0, 488 passed, over the final tree;
`tools/state.sh launch` exit 0, 37 figures banded and 0 outside.
