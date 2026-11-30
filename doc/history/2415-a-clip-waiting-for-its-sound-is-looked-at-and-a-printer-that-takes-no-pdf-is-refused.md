# 2415 — A clip waiting for its sound is looked at, and a printer that takes no PDF is refused

A host round on main at `5e025741d`, in the worktree `pdf-viewer-lane4`. It took the GTK poster
test's failure in full-workspace runs and review 2391's Y17. Each fix has a test that was first
run against the tree without the fix and seen to fail. ADRs 4095 to 4097 record the decisions.

- **The poster test.** The brief suspected a race with the clip's end. That was wrong:
  `/Mode /Open` gives the clip an infinite duration. A 1 s sleep after the activation, and the test
  pinned to one CPU beside 16 busy loops, both passed. Running 24 copies side by side reproduced
  it: the test binary run `--exact` on the test, each copy under its own `xvfb-run -a`, three
  times over. 2 of 72 failed. One failed at the limit with a clip in
  hand, a controller, no picture, no poster and no end; the other panicked in glib with "default
  main context already acquired by another thread". There were two defects:
  - `VideoPlayer::next_due` armed no look while the sound waited and no picture had been taken.
    Under load the sound's refusal arrived after every picture's wake, so the clip stalled. The
    unit test `video::tests::a_clip_waiting_for_its_sound_is_looked_at_again_before_it_holds_a_picture`
    failed at that assertion, and passes now (ADR 4097).
  - GTK's three wakes called `MainContext::invoke`, which runs the call on the waking thread when
    no thread owns the context. The window was then never found, and GTK's own thread panicked.
    They now queue an idle source through one function, `on_gtk_s_thread` (ADR 4096).
  - Results: 9 of 144 failed with the GTK fix alone, and 0 of 144 failed twice with both fixes.
    The Qt and C ABI windows look on a timer, and their tests did not share the defect. The
    winit window's wake path gets the `next_due` fix. No test changed shape and no timeout
    changed. The GTK test's comment now says why the clip cannot end under it.
- **Y17.** `Printer::submit` takes the printer's `Accepts`. Where `document-format-supported`
  lacks `application/pdf`, it sends nothing and returns `SubmissionError::NoPdf` with the formats.
  Test `print_submission::tests::a_printer_that_takes_no_pdf_is_refused_by_name_and_sent_nothing`
  failed with `Exchange("Connection refused")`, because it attempted a Print-Job. The docs of
  `press_cmyk` and of the module now say RGB is still a PDF spool. ADR 4095 supersedes ADR 3911's
  sentence, and 3911's status line says so.

Ledger: 13.4 remains `implemented`; no row changed.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p viewer-gtk -p viewer-qt -p
viewer-ffi -p viewer-ui -p viewer-host -p conformance`; `pdf-sandbox` and `pdf-media-worker
--bins` 0; nextest `--lib --bins --tests` of that set under `xvfb-run -a`: 1393 passed and 2
failed, both this record's own conformance checks before its gates paragraph and its path were
written; rustdoc `-D warnings --document-private-items` of `viewer-gtk` and `viewer-host` 0. The
reverse dependents `viewer-confined` and `viewer-device`: clippy 0, nextest 0 (221 passed). `cargo
test -p conformance` 0 (488 passed) after this paragraph was added. `fuzz` does not use `viewer-host`.
