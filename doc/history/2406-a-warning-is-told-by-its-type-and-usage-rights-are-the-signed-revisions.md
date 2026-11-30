# 2406 — A warning is told by its type, and usage rights are the signed revision's

Round 2406, in the worktree `pdf-viewer-lane4`, on main at `93dc95517` (begun on `1e36a681d`). It fixed review 2388's
Y19 and the `/UR3` hole round 2405 left (ADR 4058's Consequences). Each fix has a test that was
seen to fail with the fix reversed and the test kept. ADRs 4062 and 4063.

- **Y19** (ADR 4062): `viewer_host::Warning` is a level's warning and `viewer_host::Said` a
  sentence that remembers carrying one; `NativeWindow::warn` and `speak` tell them.
  `Sending::Warn`, `Unpacking::Warn`, `Remote::Supply`'s note, `Handing::Hand`'s note,
  `Launched::Hand { warning }`, `submit::Reply`'s notes, `hand_over_media` and the trusted lists'
  `Refreshed::said` carry the types. The C ABI's window kept no warning for a launched file; it
  now words its own hand-over around the warning. `viewer-ui`'s terminal hosts print through
  `Display`.
  Tests: `viewer-ffi` `window/warning_tests.rs` (clip, remote document, launched document,
  embedded document, each under `/HideWindowUI` at `warn`) and
  `trusted_list_tests.rs::warn_is_heard_where_the_document_hid_the_status_line`: all five failed on
  main, the launched one for the missing sentence. The sweep `viewer-host/tests/every_warning_is_told.rs`
  failed on main naming `native_window.rs` 2517, 2532, 2544 and `requests.rs` 501, 684.
- **`/UR3`** (ADR 4063): `pdf_signature::signature::usage_rights_signatures` reads `/Perms /UR3`
  from every revision, and `usage_rights_of` reads Table 258's rights from a given revision.
  `viewer_core::notes` reports every such signature and ranks against the signed revision's
  rights. Test: `notes.rs::a_usage_rights_signature_an_update_dropped_is_still_reported_and_ranked`
  (main said nothing at all), and two in `pdf-signature`'s `revision.rs`.
- **Against round 2405**: both rewrote `notes.rs`'s `Compared::of`. The round moved onto main
  after 2405's merge and keeps both blocks, `asks` on `current_level` and `grants_rights`.

Left: the submission path is held by the sweep and the shared `Reply` type, not by a window test
that presses a submit button.

**Gates.** Over `-p viewer-host -p viewer-ffi -p viewer-ui -p pdf-signature -p viewer-core -p
conformance -p viewer-gtk -p viewer-qt -p viewer-confined -p viewer-device`: fmt exit 0; clippy
`-D warnings --all-targets` exit 0; `cargo build -p pdf-sandbox --bins` exit 0; nextest `--lib
--bins --tests` under `xvfb-run -a` 3013 passed, 15 skipped, exit 0, no difference from
`expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` of `viewer-host`, `viewer-ffi`, `viewer-ui`, `pdf-signature` and
`viewer-core` exit 0; `cd fuzz && cargo check --bins` exit 0 (public types changed); `cargo test -p
conformance --no-fail-fast` exit 0, 487 passed; `tools/state.sh launch` exit 0 on
`1e36a681d`, before the move, 37 figures banded and 0 outside.
