# 2622 — Windows offers its keyboard's language, and the PDF/UA leftovers close

2026-12-08, `pdf-viewer-lane6` on main 364d22373 with rounds 2616 and 2618 (unmerged). Records
2594, 2598 and 2615, each Left 2; record 2589's Left 3 and 4.

- **Windows' keyboard language (ADR 5181)**: `viewer_host::typing::Source` — `Locale` (POSIX's
  `LC_CTYPE` order, as before) or `KeyboardLayout`, `Source::HERE` on Windows, which reads nothing
  from the environment. The thread that owns a Windows window and gets its keystrokes is the
  host's, and the library's `unsafe` is held to the ABI's forms, so the WinUI host reads the layout:
  `Quorra.App/KeyboardLanguage.cs`, `GetKeyboardLayout(0)` on the dialogue's thread, its low word
  named by `LCIDToLocaleName`, read when the `TYPING_LANGUAGE` record arrives — the first stating
  save — and never at launch. The cue is the record's: starting text and reason both empty. No
  entry point added; ADR 4903's counts unmoved.
- **Tests**: viewer-host `the_platform_s_reading_follows_its_source` (the seam: POSIX order, an
  empty variable passed over, `KeyboardLayout` reading none whatever `LANG` says); viewer-ffi's
  first record gives no reason; `Quorra.Chrome.Tests` names 0x0C07, 0x0409, 0x241A and 0, and on
  Windows reads the running thread's layout; `tools/dotnet-check.sh` copies the file and compiles
  it here. On the notebook (.NET SDK 10.0.404 installed by winget): `Keyboard language: this
  thread's layout states de-DE.`; `Quorra.App` builds, Release x64, 0 errors (one warning: no
  `viewer_ffi.dll` beside it); the dialogue itself was not driven.
- **The C ABI's preferences record**: already there — `quorra_window_preferences_typing`, the
  `PREFERENCES` record's third line, the C# declaration, in f9ca73438 (round 2598).
- **Record 2589's Left 3**: a shown symbolic font whose removal forfeits the exemption takes the
  map its removed encoding states — f9ca73438 (ADR 5038). **Left 4**: Q2079 is answered (A2079)
  and built in bea418739; the embedded PDFs' derive waits on the owner asking for it (A55 offers
  the mode, never by default; record 2581 left it "if the owner asks"), so nothing is owed.

**Left, in order.** (1) Record 2615's Left 1, the confined window's save (round 2620's lane). (2)
The WinUI dialogue driven on the notebook with `viewer_ffi.dll` built there (`tools/drive-windows.sh`).
(3) A GTK or Qt build for Windows would read the layout as the WinUI host does; neither is built.

**Gates.** Over viewer-host, viewer-ffi, viewer-ui, viewer-gtk, viewer-qt, viewer-confined and
viewer-device: fmt 0; clippy `-D warnings --all-targets` 0; `platform-check --lint
x86_64-pc-windows-gnu` 0; pdf-sandbox bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run
-a` 1338 of 1338, the manifest's difference none; rustdoc private of viewer-host and viewer-ffi 0;
`tools/dotnet-check.sh` 0; no public type changed (two items added), so no fuzz; conformance
0 after `git add -N`.
