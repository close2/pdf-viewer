# 2620 — The confined window passes a control's press, edits notes, holds tabs and saves

2026-12-08, `pdf-viewer-lane5`, branch `round-2620` on rounds 2615 and 2617 over main `faad7558a`.

- **Row 2's rest (ADR 5165)**: a capture-phase controller on the confined overlay tells the
  worker's viewer the press on a placed control and its release (`pointer_through_a_control`, as
  in process), so a widget's `/AA` `/D` and `/U` run there. The in-process note editor is now one
  type, `host::NoteEditor` (`open`, `follow`), with `PlacedPopup` and `note_place` shared; the
  confined window puts it in its overlay and sends `Edit::SetNoteText`.
- **A second document (ADR 5166)**: `confined::tabs::Strip` holds a `GtkNotebook` and one
  `ConfinedWindow` per document, each with its own worker. Ctrl+O, Ctrl+Tab and Ctrl+W are the
  shared table's rows; files named after the first open behind it. The device's lane goes with
  the front tab; a second device per tab was refused (the lock is held for a device's life).
- **Saving (ADR 5167)**: Ctrl+S and `s` go through `Typing::ahead` over the worker's
  `SaveReadsTypingLanguage` (asked only while dirty), then the clock, the language and the save;
  the question is the in-process dialogue as a function (`host::typing_question`); the bytes of
  `Event::Saved` are written by `viewer_host::saving::saved`. The "not saved here" sentence is gone.
- **Tests**, beside the in-process viewer: a press on the entry runs the field's `/D` go-to in both;
  a note retyped answers the same window; two documents have two workers, a key turns only the
  front, Ctrl+W ends that worker only; a filled field is written as `<stem>.edited.pdf`; a note in a
  document claiming ISO 14289-1 asks once and the answer is the update's `/Lang`. Planted: the
  press not sent, the edit not sent, keys to the first tab instead of the front, the write
  dropped, and the answer inverted — each failed its test.

**Gates.** Over `viewer-confined viewer-host viewer-gtk viewer-qt viewer-ffi viewer-ui`: fmt 0,
clippy `-D warnings --all-targets` 0 (after fixes); gnu lint 0; `pdf-sandbox`, `pdf-media-worker`,
`pdf-transform` and the six crates' bins 0; nextest `-j 8` under `xvfb-run -a` 1 239 of 1 239,
failures equal to `expected-failures-current.json` (none); `cargo test -p viewer-gtk --lib` 88 of
88; rustdoc private of viewer-gtk 0 (after one private link); conformance 0 (after this paragraph).

**Trap.** The test-support files shared by `#[path]` are loaded once per crate
(`clippy::duplicate_mod`): the confined tests read the in-process tests' copy through
`host::{typed_note, typing_question}`.

**Left, in order.** (1) The panels, accessibility, printing and `Event::NeedsFile`. (2) Media,
scripts, the archival conversion and a copy encrypted afresh. Then `--confined` as the default,
and `viewer-qt` on the same seams.
