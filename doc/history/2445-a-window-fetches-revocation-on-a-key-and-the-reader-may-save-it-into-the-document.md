# 2445 — A window fetches revocation on a key, and the reader may save it into the document

Round 2445, in `pdf-viewer-lane4`, on main at `2cde1ada9`, built ADR 4197's step 5 and the DSS
save round 2441 left; each step's test was seen to fail with the step planted out. ADRs 4215, 4216.

- **The store is written** (ADR 4215). `pdf_signature::store_update::extended` extends §12.8.4.3's
  `/DSS` by one §7.5.6 update: every entry and `/VRI` kept, each array gaining the encodings it
  does not hold byte for byte, no `/VRI` added, nothing new refused. `viewer_core::Command::
  SaveRevocation` marks the fetched material and runs `Command::Save`; every later save appends
  the store's update after its own. Across `viewer-confined`'s protocol (tag 63). Tests:
  `store_update/tests.rs` (three), and `viewer-core/tests/fetched_revocation.rs::the_fetched_
  material_saved_into_the_store_answers_the_status_on_reopening` — the file reopened answers the
  status from its store with nothing fetched, and its report reads the update as validation
  material, not a change to what was signed.
- **The window act** (ADR 4216). Shift + R (`WindowAct::FetchRevocation`) and Ctrl + Shift + R
  (`WindowAct::SaveRevocation`) in `keys`, both in `menu::ENTRIES`; `NativeWindow::fetch_revocation`
  asks the level, puts `Asked::Revocation` naming every URL, or starts one thread per location;
  GTK, Qt, `viewer-ffi`'s window (acts 26 and 27, `quorra.h`, the C# constants) and `viewer-ui`'s
  `quorra` dispatch to it. Tests: `keys::tests::shift_r_fetches_the_revocation_status_and_control_
  saves_it`, the menu's pinned labels, and `viewer-ffi`'s `window/revocation_tests.rs` (refuse,
  ask and no, send over a loopback server then the save), on a new fixture
  `fetched_revocation_loopback/` that `generate.sh` made with `CRL_URL`/`OCSP_URL` naming
  `127.0.0.1:47391`.

Ledger: §12.8.4.3 stays `implemented`, its row now naming the writer and its tests.

Not run: the Windows host's C# (no `dotnet`); `cargo check --target x86_64-pc-windows-gnu` of
`viewer-ffi` stops at `ring`'s build script (no `x86_64-w64-mingw32-gcc`), so the reach was
`pdf-signature`, `viewer-core` and `viewer-confined`, exit 0. GTK's and Qt's own suites carry no Shift + R test: their dispatch is one
line to the shared trait the `viewer-ffi` window test drives.

**Gates.** Over `-p pdf-signature -p viewer-core -p viewer-confined -p viewer-host -p viewer-ffi
-p viewer-gtk -p viewer-qt -p viewer-ui -p pdf-transform -p pdf-archive`: fmt and clippy `-D
warnings --all-targets` exit 0 (after three lint fixes of this round's own code); the four worker
binaries built, exit 0; nextest `--lib --bins --tests` under `xvfb-run -a` exit 100, 4507 of 4510 —
three this round's own counts (the shifted-key table, the header's acts, the C program's act
count), fixed and passing re-run with every touched crate's tests, so nothing against
`expected-failures-current.json`; rustdoc of the seven library crates exit 0; fuzz `cargo check
--bins` exit 0; conformance exit 101 on this record's unwritten gates alone. No launch is owed:
neither `pdf-syntax` nor `pdf-model` changed.
