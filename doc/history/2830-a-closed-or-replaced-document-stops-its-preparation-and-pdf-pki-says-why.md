# 2830 — A closed or replaced document stops its preparation, and pdf-pki says why

2026-12-12, `pdf-viewer-lane6`, branch `round-2830` (`main` after 2825). The audit lane: ADR 6805's
consequence, form stage 4's stale sentence, and review 2315-E15's `pdf-pki` remainder.

- **The windows' reopen** (ADR 6845). `viewer_host::Preparing` holds a preparation's answer and its
  `PreparationStop`, and dropping it raises the flag. `forget_if_superseded` drops it for a
  `Command::Close` of its document or a `Command::Open` under its identity, before the core handles
  it: commands, because a replacement raises no `Event::Closed`. GTK, Qt and the C window call it in
  the shared `through_the_viewer` (the handle moved into `WindowState`); `quorra` at the top of
  `pump`. A closing window stops it by the same drop. `PreparationStop::raised` is new and public.
  Failing first: the four hosts' tests and `preparing::tests` did not compile. Tests: a reopen in
  each of the four windows (GTK under `xvfb-run -a`), a close of another document leaving it running.
- **Form stage 4**: "the confined window is pinned `off`" replaced by what the code does — the level
  crosses as a command, each run comes back to the window's runner (ADRs 5382, 5397, 5501);
  `window_runners.rs` added to the Maintenance note.
- **pdf-pki's 31 `|_|` sites** (ADR 6846): 13 carry their cause (`OaepParameterError::Der`,
  `EnvelopeError::Agreement`, `EnvelopeError::Unwrap`, a vector `Malformed` by name); 9 sites and one
  arm stay `Decryption` because the cause is the secret's (RSA decryption per RFC 8017 7.1.2/7.2.2,
  CBC padding, RFC 3394's integrity check, a recovered content key's length), each saying why; 8 name
  a unit-struct cause as their pattern (`|InvalidLength|`), so the compiler holds that nothing is
  dropped; one `u64::try_from` count stays. `pdf-syntax` now reads `Agreement`/`Unwrap` as the
  envelope's fault (`UnsupportedEncryption`), not the key's.
- Teaching: page 7, form 2/3/4/6/whole, copy 2/3/5/whole, signature 5 re-read for the preparation
  (none names it) and stamped; form 4 corrected.

Ledger: no row moved (no ISO clause touched). `expected-failures-current.json` unchanged (empty).
No owner audit file edited.

**Gates.** `final.sh` (`-p pdf-pki pdf-syntax pdf-signature pdf-script-worker print-windows
viewer-accessibility viewer-confined viewer-core viewer-device viewer-ffi viewer-gtk viewer-host
viewer-qt viewer-ui`, with `audit-diff` and `fuzz`), one run on the final source: fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3796 of 3796),
audit-diff 0 (failed 0, expected 0), doc 0, fuzz 0; conf 100 on this paragraph's placeholder alone
(539 of 540), so `cargo nextest run -p conformance` was run again on this record: 0 (540 of 540).

**Left, in order.** (1) Q2326's answer, then C07. (2) Q2312's answer, then `quorra-print`'s list.
(3) A document opened after launch is prepared nowhere; whether the windows should is unasked.
(4) Q2302's answer, then ADR 6614's switches. (5) `pdf-transform`'s and `pdf-signature`'s `|_|` sites.
