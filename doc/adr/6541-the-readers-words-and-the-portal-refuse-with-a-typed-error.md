# 6541 — The reader's words and the desktop portal refuse with a typed error

Session 2792. Status: **accepted**. Context: CLAUDE.md principles 1 and 3; review 2315 finding E13's
remainder; ADR 6510 (the shape, and where the type stopped); ADR 3202 (the portal). Code:
`crates/viewer-host/src/policy/errors.rs`, `policy/{settings,words,media}.rs`, `reader.rs`,
`typing.rs`, `preferences.rs`, `archiving.rs`, `submit/reach.rs`, `form.rs`, `native_window.rs`;
`crates/viewer-ffi/src/settings.rs` and `window/opening.rs`. Test: `crates/viewer-host/tests/word_errors.rs`.

## Context

ADR 6510 typed `policy.rs`'s reads and stopped at four places that turned the type back into a
sentence, because the readers under them still refused in sentences: `Words::take`,
`ReaderWords::take`, `Preferences::set` and the form's `Commit::refusal`. The rest of E13 was
`media.rs`'s `Opener` and its portal call, and `Settings::set` and `Words::{set, state}`. Every
one of the premises held. Failing first: `tests/word_errors.rs` did not compile, because none of
`WordError`, `PortalError` or `SettingError::NoLevelBetween` existed.

## Decision

The same shape as ADRs 6477 and 6510, **every message kept byte for byte**.

- **`WordError`**, for one of the reader's words or the value after it: `NoValue { word, wants }`,
  `NotAFile`, `NotADirectory`, the three `--archive` refusals, the three `--proxy` refusals,
  `NotALanguageTag` (which carries `pdf_model::view::NotALanguageTag` as its source), and
  `Setting`, which carries a `SettingError` whole. `ReaderWords::take`, `Words::{take, state}`,
  `archiving::chosen`, `reach::proxy` and `Typing::{word, after}` return it, so a settings word
  and a reader word reach a command line as one type, as `Settings::take` made the settings one.
- **`SettingError::NoLevelBetween`**: `Settings::set` and `Words::set` given *ask* or *warn* for
  `--separations=`, a preference with two settings.
- `Preferences::set` answers `SettingError` and `set_with_typing` `WordError`; `Commit::refusal`
  is `Option<ReadRefusal>`, `commit_of`'s own type.
- **`Opener` names its own error** as an associated type, as `link_through`'s opener names any
  `Display` (ADR 6510): the portal's is **`PortalError`** (`NoPortal`, `NotCalled`, `NoWaiter`),
  the C ABI window's is its own `NotUtf8`, and a test's double reads with `io::Error`. `hand_media`
  and `hand_over_media_to` take any opener.

**Where the type stops now.** Only where the whole answer is a sentence for a person and nothing
is left to decide: `hand_media`, whose answer on both arms is what a window says; a window's
`preferences_said` and the commit's `say`; the language question's `refused`, which is put again
whatever the refusal was; the C ABI's `Stated::refusal`, which is text across the boundary; and
the GTK and Qt binaries' command-line readers, which print the sentence and exit.

## Consequences

- None of the four places ADR 6510 named has a `String` error, and under `viewer-host`'s `policy`
  module only `hand_media` and the private `write_private` beneath it keep one, for the reason
  above. E13 is closed.
- A sentence reworded, or a refusal moved to another variant, fails `word_errors` by name.
- A host offering *ask* can now ask again for the one word that was wrong.
