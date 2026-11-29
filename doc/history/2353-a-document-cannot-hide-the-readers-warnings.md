# 2353 — A document cannot hide the reader's warnings, an unknown clip is never handed to a desktop handler, and the confined window says what it drew

Session 2353, 2026-11-29. ADRs 3981 to 3984. Review 2342 findings H01 and H02, review 2339 U03
and U07, review 2338 V03 and V04.

**H02.** `Presenting::heard` and `NativeWindow::tell`. A refusal, a `warn` sentence or a repair
note said while `/HideWindowUI` or full screen hides the status line brings the line back, so it
carries the sentence. The line stays until the reader next enters or leaves full screen. The
three hosts already apply `Presenting::chrome`, so none changed (ADR 3981). Tests:
`presentation.rs::a_sentence_the_reader_is_owed_brings_a_hidden_status_line_back`, and in the
Windows path `viewer-ffi`'s `a_warning_said_in_full_screen_brings_the_status_line_back`, which
failed with `warned` planted back to `say`.

**U03.** `file_name_for` answers `None` outside `MEDIA_ENDINGS`, and `handing` refuses such a clip
by name at every level. `hand_media` refuses a `Handed::Written` whose name the table did not
choose (ADR 3982). Two tests (a desktop entry, a JAR, an ELF and a shell script, with and without
`/CT`) failed before the fix. `what_no_level_lets_through` and `played_sounds`' four-level test now
state a named type, and the naming test asserts `None`.

**U07.** `wire::sentence` writes every control character as its escape, inside the byte bound
(ADR 3983). `a_sentence_carries_no_control_character` failed before.

**V03, V04, H01** (ADR 3984). `pricing::Spoken` names a page the worker's window draws past
`WARN`: one terminal line when the route changes, and a title note while it holds. Both windows
say a declined function shading on the terminal and in the title, through
`viewer_host::status::function_shadings`. `quorra-confined` now carries the refusals home.
A lane-less window's title carries `NO_DEVICE_TITLE`. The V03, V04 and H01 tests were seen to
fail only as missing items (compile errors), and H01's failed on its title before the fix. No
toolkit drive was run. Windows was not built: `Quorra.App` reads the title and chrome records,
whose Rust side is what was tested.

Ledger: §12.2 (departed) and §13.2.4.2 (implemented) keep their status, and each note now says
what changed.

**Gates.** fmt 0; clippy `-D warnings --all-targets` (`-p viewer-host -p viewer-confined -p
viewer-core -p conformance -p viewer-ffi -p viewer-ui -p pdf-media-worker`) 0; `pdf-sandbox --bins`
0; nextest `--lib --bins --tests` of the seven under `xvfb-run -a`, 2156 of 2157 before this
paragraph existed, the one failure this record's own gate; `cargo test -p conformance` 0; rustdoc
`-D warnings --document-private-items` 0; `cd fuzz && cargo check --bins` 0; `state.sh --round 2353 launch` 0, 37 figures banded, 0 outside.
