# 2510 — Nothing changes a document while it prints, and silence after expiry is unknown

A building round on main at `c2a6e8a05`, worked in the worktree `pdf-viewer-lane5`. It closes the
"left" item of record 2508 and the review 2468 findings S01 and S02. Each one first had a failing
test.

- **The print hold (ADR 4363).** `Viewer::held_by_the_print` runs while a document is in print
  intent. It drops a `Tick` (`Query::TimerDue` answers none), and it keeps `Respond` and
  `Unanswered`, says they wait, and runs them after the job. `Printing::Finish` ends every
  document's print intent. On main, `script_timers.rs`'s two new tests failed: a 5 000 ms tick
  mid-job ran the timer (`TimerDue` was `Some(500)`), and an FDF import ran during the job. Both
  pass now. `WindowState::printing` is shared: set from `Event::Printing`, cleared by
  `NativeWindow::finish_the_print`. The shared `open_the_next` lets an arrival wait. GTK and Qt
  dropped their own flags. The C window refuses a tab chosen or closed mid-job and says so.
  `chrome_tests::a_standing_print_holds_the_clock_and_the_tabs_until_it_ends` (viewer-ffi) covers
  `/Dur`, close and open-beside. Qt holds a person's inputs with `busy_` and the dialogue's
  modality (census below), and its ticks and answers reach the core's hold.
- **2468-S01 (ADR 4364).** `Scope::not_after`, `CertificateList::expired_certs_on_crl`
  (2.5.29.60) and `issued_after_expiry`. A list, or an OCSP good, issued after the certificate
  expired is `Unknown(IssuedAfterExpiry)`, unless `expiredCertsOnCRL` or the archive cutoff is at
  or before the expiry. Fixtures: `pdf-signature/tests/fixtures/silence_in_scope/generate.py`.
  With the check disabled, both cases answered Good.
- **2468-S02 (ADR 4365).** A critical entry extension outside the three that are read makes an
  unlisted certificate `Unknown(UnrecognisedCriticalExtension)`. A listed one stays Revoked.
  The failing state on main was not run; it is read from the code, which never read
  `critical`.

**Census (Sonnet).** In the Qt window, `runThePrintDialogue` takes `busy_` only after
`dialog.exec()` (window.cpp:2602). Before that point timers and arrivals could reach the host;
the core hold and the shared arrival hold now cover them. The C window had no hold at all.

**Left.** Qt's tab strip in the standing preview is not held, and Finish reverts whichever
document printed. Neither path is on launch or turn: the hold walks the documents once per command.

**Gates.** One `-p` set: pdf-signature, viewer-core, viewer-host, viewer-gtk, viewer-qt,
viewer-ffi, viewer-confined, viewer-ui, viewer-accessibility, viewer-device, pdf-archive,
pdf-transform and pdf-model. fmt 0; clippy `-D warnings --all-targets` 0; nextest `--lib --bins
--tests` under `xvfb-run -a`: 7981 passed, failures equal the empty manifest. rustdoc
`-D warnings --document-private-items` 0; `cd fuzz && cargo check --bins` 0. `cargo test -p
conformance`: 0, after one EN 319 102-1 quotation went inline (two runs of 101 before).
