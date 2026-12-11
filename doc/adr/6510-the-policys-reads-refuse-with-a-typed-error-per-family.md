# 6510 — The policy's reads refuse with a typed error, one per family

Session 2788. Status: **accepted**. Context: CLAUDE.md principles 1 and 3; review 2315 finding E13;
ADR 6477 (the shape this follows); ADR 3280 (the opener a host supplies). Code:
`crates/viewer-host/src/policy/errors.rs`, `policy.rs`, `policy/{settings,launched,media,document_acts}.rs`,
`printing/losses.rs`, `documents.rs`, `form.rs`, `native_window.rs`; `crates/viewer-ffi/src/window.rs`
and `window/opening.rs`. Test: `crates/viewer-host/tests/policy_errors.rs`.

## Context

`policy.rs` had nineteen functions whose error was a `String`. A host that offers *ask* and *warn*
could only tell a word that set nothing, a file it could not read and an act the policy declined
apart by reading the English. One part of the finding did not hold. `restrictions()` reads the
`--restrictions=` list from a command line and reads no settings file, so the finding's test of
a malformed settings file had no file to read. The test written instead matches each read's
variant and sentence. Failing first: `tests/policy_errors.rs` did not compile.

## Decision

The same shape as ADR 6477: one `thiserror` enum per family, **every message kept byte for byte**.

- **`SettingError`**, for a word given for a setting: `NoRestrictions`, `NotALevel`,
  `NotAnOperation`, `NoSuchWord { setting, word }` and `NotABudget`. `Setting` names the eleven
  settings whose word comes from a fixed list. Five of them have their parsers in the submodules
  (launched documents, media files, imported data, full screen) and in `printing` (print losses).
  `Settings::take` reads all eleven, so they take the same type and `take` answers with one.
- **`ReadRefusal`**, for a file read for a document or a person: `Import` carries
  `ImportRefusal` whole, which `read_import` used to flatten with `to_string`. The others are
  `Unnamed`, `NotAFile`, `NotADocument`, `OverTheLimit`, and `Unreadable` and `Unopenable` with
  the file system's error as their source. `documents.rs`'s `bytes()` and `form::commit_of`
  return it too.
- **`ChooserRefusal`** (`NotAFileSelect`) and **`ExtractionRefusal`** (`Fragment`, `Activated`),
  one type for each act the policy declines, because each caller asks about one act.
- **`HandOverError`** (`NoScheme`, `NotStarted`, `NoWaiter`), for `open_uri`, `handable_uri` and
  `launched::hand_over`. `NativeWindow::hand_link_over` returns it as well: both of its
  implementations fail only through these functions.
- `link_through` and `answered_through` take an opener whose error is any `Display`, so
  `open_uri`'s error and a host's own each keep their type, and the sentence is the `Display`.

**Where the type stops.** Some functions answer with nothing but one sentence for a person,
built from readers whose own refusals are still strings: the command line's `Words::take` and
`Reader::take`, the preferences dialogue's `Preferences::set`, and the form's `Commit::refusal`.
Each of these converts with `to_string()` on the one line that calls a typed read. Typing those
readers (`reader.rs`, `typing.rs`, `words.rs`) is their own work. Until then, the typed value
reaches every caller that can still decide something.

## Consequences

- `policy.rs` has no function whose error is a `String`. The rest of the module is review 2315
  E13's remainder: `media.rs`'s `Opener` and the portal call, and `words.rs`'s and `settings.rs`'s
  `set`, `state` and `read`.
- A sentence reworded, or a refusal moved to another variant, fails `policy_errors` by name.
