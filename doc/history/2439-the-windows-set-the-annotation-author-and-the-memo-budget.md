# 2439 — The windows set the annotation author and the memo budget

A host round on main at `1c57ffbd2`, in the worktree `pdf-viewer-lane5`. It took two of the three
items the brief named. Each was checked at HEAD first, and each was still unbuilt there: the
author and the budget were reached only by `--annotation-author`, `--document-memo` and the C ABI.
ADR 4191 records the decision. ADRs 4192 to 4194 and Q1568 are unused.

- **Author and memo budget (A1346, A1283; ADR 4191).** There is one Preferences dialogue: "Preferences…"
  under Document, and Control + Shift + P on any layout. `viewer_host::Preferences` reads both entries
  with the command line's parser and sends `Command::Author` and `Command::MemoBudget`. The value
  is held in `WindowState` for the window's life, starting from the words. The launch join sends
  it again where the dialogue moved it. Each toolkit shows it in its own form: GTK has a modal window,
  Qt a `QDialog` behind `QtUpdate::preferences`, and the C ABI `QUORRA_OWED_PREFERENCES` with
  `quorra_window_preferences` and `QUORRA_ACT_PREFERENCES`. In the Windows host, a `ContentDialog`
  shows the record, and the NavigationView's settings item presses the chord. `quorra`'s key
  names the two words instead. Red at HEAD: `preferences.rs` and the new GTK and Qt tests did not
  compile. Tests: `preferences::tests` (four), `chrome_tests::the_preferences_dialogue_sets_the_author_and_the_memo_budget`
  (a real GTK dialogue, filled and Set), and `menus_and_keys::the_preferences_entry_asks_for_the_dialogue_and_its_answer_sets_both`.
- **Not built: "Save a copy encrypted afresh"** (ADR 4172). `pdf-transform` depends on
  `viewer-core`, so the core cannot call `Protect` or optimize's copy-with-edits. The edits live
  in the core's `ViewState`, so the host cannot run it either. The way through is
  in the round's report: a closure copy with edits in `pdf-syntax`, beside `Assembly`.

The Windows host was edited and not built, because this machine has no `dotnet`. The
`tools/drive-windows.sh` drive was not run, because `python3-pikepdf` is not installed.

Ledger: no row moved. These are host preferences, and §12.5.6.2 Table 172's `/T` stays as it is.

**Gates.** These ran over `-p viewer-host -p viewer-gtk -p viewer-qt -p viewer-ffi -p viewer-ui
-p viewer-confined -p viewer-device`. fmt gave 0. clippy `-D warnings --all-targets` gave 0.
`pdf-sandbox --bins` gave 0. The first nextest `--lib --bins --tests` under `xvfb-run -a` ran 1171
and failed 7: the C ABI's stated entry-point, `unsafe`, constant and C-program counts, and two key
and menu tables that state Control + Shift + P. Each was brought level, and the second run passed
1171 of 1171, against an empty `expected-failures-current.json`. Rustdoc `-D warnings
--document-private-items` gave 0 for the five touched crates. `cargo test -p conformance` gave 0.
`fuzz` is not owed, because no public type it reaches changed.
