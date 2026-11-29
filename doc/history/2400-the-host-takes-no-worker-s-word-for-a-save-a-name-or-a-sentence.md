# 2400 — The host takes no worker's word for a save, a name or a sentence

Round 2400, in the worktree `pdf-viewer-lane4`, on main at `0702db141`. It fixed review 2385's
W01, W02, W03, W04, W06 and W07, each by a test that was seen to fail with the defect planted
back and to pass with the fix. ADRs 4039 to 4042.

- **W01** (ADR 4039): `quorra-confined` writes a worker's `Event::Saved` only while a save the
  reader asked for is owed (`saves_owed`, raised by Control and S, cleared when a dead worker is
  replaced), and only through `viewer_host::saving::saved_update`, which checks that the bytes
  begin with the document on disk (§7.5.6) before ADR 4031's writer takes them. The check is
  `untrusted::appended`, and `pdf-vfs`'s `check_appended` now calls it too. The window's tests that
  asserted the unchecked write now save an append after an asked save.
- **W02, W03, W07** (ADR 4040): `pdf_sandbox::untrusted` is the one escape, re-exported by
  `confined-transport` and `viewer-host`. Its set is `Cc` plus Unicode's `Bidi_Control`, and
  `SENTENCE_BYTES` bounds a sentence. It covers the worker's standard error echo and last words,
  `viewer-confined`'s refusal, `quorra-confined`'s `stop`, the transform broker's `OUT` and
  `ERR`, `pdf-sandbox`'s `Undecodable` and `stopped_by`, the media `sentence`, and
  `script_asks`' `put`, `title` and `answered`. A dialogue's body is cut at 16 KiB.
- **W04** (ADR 4042): an image name that is not what `safe_name` makes of it, is hidden, or holds
  an escaped character refuses the worker's answer by name. A `FILES` answer that sends one name
  twice is `WireError::Repeated`.
- **W06** (ADR 4041): the transform broker refuses a name opened twice in a pass and holds no more
  than 256 outputs open at once.

Left: W05 (a build stamp in every greeting needs a stamp per worker crate, not
`confined-transport`'s own); W08 to W11. The transform test checks `OpenedSinks` and the escape.
It does not run a scripted worker through the broker loop, because no such harness exists.

**Gates.** Over `-p viewer-ui -p viewer-confined -p confined-transport -p pdf-vfs -p pdf-transform
-p pdf-sandbox -p pdf-media-worker -p viewer-host`: fmt exit 0; clippy `-D warnings --all-targets`
exit 0; `cargo build -p pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` 2628 passed, 42
skipped, exit 0, and no failure against `expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` exit 0 for each; `cd fuzz && cargo check --bins` exit 0;
`tools/state.sh launch` exit 0, 37 figures banded and 0 outside; `cargo test -p conformance` exit 0.
