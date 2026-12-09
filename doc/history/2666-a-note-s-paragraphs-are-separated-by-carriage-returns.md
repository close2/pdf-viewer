# 2666 — A note's paragraphs are separated by carriage returns, in every window

2026-12-09, `pdf-viewer-lane4` on branch `round-2666` (d20174fd7, `round-2665`).

- **The construction (ADR 5533)**: §12.5.6.2 as Issue #90 corrects it — *When providing the Contents
  key, if separating text into paragraphs, a CARRIAGE RETURN (0Dh) shall be used* — is applied where
  the model records a retyping: `ViewState::set_note_text` holds `popup::as_written(text)`, a line
  feed one carriage return and a CR LF pair (one break, ADR 1798) one carriage return. Below every
  caller: the three windows, the confined protocol, the C ABI. `quorra`'s Enter types `\r`, and its
  text-changing keys are `note_typed`, which sends the written text and moves the caret by
  `popup::as_written_offset` (a caret between a pair's halves stands before it); a key that changes
  nothing sends nothing. GTK's buffer and Qt's document keep their own separators while open and are
  never reset from the answer, so their offsets are untouched.
- **Tests that failed first** (plant: the model stores the text as given, `quorra` inserts `\n` and
  sends its splice unwritten — all five failed, by assertion): `viewer-core`
  `headless::a_retyped_note_s_paragraphs_are_separated_by_carriage_returns_through_save_and_reopen`
  (LF and CR LF in, CR held, saved, reopened as CR — §7.3.4.2 makes the reopen the escape's test —
  and undone); `quorra` `typing::annotations::tests` (Enter, and a caret across CR LF, LF and a
  Backspace over the pair); `viewer-qt` `a_note_typed_into_the_qt_editor_…` (`set_note` with Qt's
  line feed); `viewer-gtk`'s confined note test, the editor's buffer given `one\ntwo` and the worker
  heard `one\rtwo`. `pdf-model` unit tests of the two functions.
- **Ledger**: §12.5.6.2 stays `implemented`; its note states the writer's half, code and tests added.
- **`doc/todo/30`**: the item is replaced by its remainder, §12.5.6.6's free text (ADR 5533's
  "Not decided here").

**Trap.** `viewer-gtk`'s confined tests spawn `viewer-confined`'s `pdf-view-worker`, which nextest of
`-p viewer-gtk` does not build: a worker stale against `pdf-model` was killed by signal 9 three times
and the tests timed out at 120 s. Build `-p viewer-confined --bins` beside `pdf-sandbox`'s (trap 10).

**Gates.** Over pdf-model, viewer-core, viewer-ui, viewer-gtk and viewer-qt: fmt 0, clippy `-D
warnings --all-targets` 0; the bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` with
viewer-host, viewer-confined and viewer-ffi 5 499 of 5 507, the eight script tests failing on a stale
`pdf-script-worker` ("built from other sources") and 9 of 9 after `cargo build -p pdf-script-worker
--bins`, the manifest expecting none; `cargo test -p viewer-gtk --lib` 122 of 122; rustdoc private 0;
the Windows lint 0; conformance 0 after `git add -N` and three findings fixed. No fuzz check: no public
type changed (two functions added).

**Left, in order.** (1) §12.5.6.6's free text paragraphs (`doc/todo/30`). (2) The in-place free-text
editor in the two native windows.
