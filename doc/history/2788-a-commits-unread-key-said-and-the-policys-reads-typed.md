# 2788 — A commit's unread key said, and the host's policy reads typed

2026-12-11, `pdf-viewer-lane6`, branch `round-2788` (639be7b36). The audit lane: review 2315's E11
and E13, each re-verified first (`writing.rs`'s `generation().ok()` after the commit; `policy.rs`'s
nineteen `Result<_, String>`).

- **2315-E11** (ADR 6509), **premise in part**: the error was lost, but the next generation was
  `Provenance::Opened`, not `Foreign`, because the commit had just cleared `held.current`. So an
  edit another program made in that window went uncounted, and a write staged before it would
  have been rebased over it. The finding's `?` would undo review 2395's F13, a write that landed
  reported as failed. The key's error is now `Committed::unserved`'s sentence, and
  `OwnKey::Unread` counts the next key as foreign, which fails closed. Failing first: `a_commit`'s
  new test, whose commit said nothing.
- **2315-E13** (ADR 6510), **premise in part**: `restrictions()` reads a command line, not a
  settings file. The new types are `SettingError` (over eleven `Setting`s; the five submodule word
  parsers join it, so `Settings::take` answers with one type), `ReadRefusal` (which carries
  `ImportRefusal` whole), `ChooserRefusal`, `ExtractionRefusal` and `HandOverError`.
  `documents.rs`'s `bytes()`, `form::commit_of` and `NativeWindow::hand_link_over` carry them, and
  `link_through` and `answered_through` take an opener with any `Display` error. Every message is
  byte for byte. The type becomes a sentence only where a function's whole answer is one:
  `Words::take`, `Reader::take`, `Preferences::set` and `Commit::refusal`. The callers came from
  cargo's reverse dependencies, eight viewer crates, each checked with `--all-targets`. Failing
  first: `tests/policy_errors.rs`, four tests, which did not compile.
- Teaching: seven stages re-read whole (form 2, 4 and 6; page 7; signature 3 and 5; text 5). None
  describes these errors' types, so nothing was false; all seven stamped.

No owner audit file edited. No ledger row moved (no clause's reading changed);
`expected-failures-current.json` unchanged, its list already empty.

**Gates.** `final.sh` (`-p pdf-vfs -p pdf-fuse -p pdf-vfs-ffi -p viewer-host -p viewer-ffi -p
viewer-gtk -p viewer-qt -p viewer-ui -p viewer-confined -p viewer-device -p viewer-accessibility`,
with `audit-diff` and `fuzz`), one run on the final source, its stamps equal: fmt, clippy, bins,
windows 0; nextest 0 (1652 passed, 11 skipped; failed 0, expected 0); audit-diff, doc and fuzz 0;
conf 100 on this record's Gates line alone (539 of 540 passed), and `records` 0 once written.

**Left, in order.** (1) E13's rest: `media.rs`'s `Opener` and the portal call; `words.rs`'s and
`settings.rs`'s `set`, `state` and `read`; then `reader.rs` and `typing.rs`, whose sentences end
the type today. (2) Q067's E14 to E17. (3) `Backing::commit_over` answering the key it wrote
(ADR 6509). (4) Read, not changed: `current_in` rebuilds a dead worker's unchanged generation as
`Provenance::Foreign`, because `held.current` is still set. A candidate finding.
