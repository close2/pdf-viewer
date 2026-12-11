# 2792 — The reader's words and the portal typed, and a form-library call refuses by variant

2026-12-11, `pdf-viewer-lane6`, branch `round-2792` (7a3ab24d4). The audit lane: review 2315's E13
remainder and E14, each re-verified first.

- **2315-E13, the rest** (ADR 6541), **premise held**: `Settings::set`, `Words::{set, state,
  take}` and the four places ADR 6510 turned the type back into a sentence (`Words::take`,
  `ReaderWords::take`, `Preferences::set`, `Commit::refusal`) are typed. `WordError` covers the
  reader's words and their values, `--archive`, `--proxy` and `--typing-language` among them, and
  carries a `SettingError` whole; `SettingError::NoLevelBetween` is `--separations=` at *ask* or
  *warn*. `Opener` names its error as an associated type: the portal's `PortalError`, the C ABI
  window's `NotUtf8`. Every message is byte for byte. The type ends only where the whole answer
  is a sentence: `hand_media`, a window's `say`, the language question, the C ABI's text, and the
  GTK and Qt binaries' command-line readers. Callers came from cargo's reverse dependencies, the
  eight viewer crates. Failing first: `tests/word_errors.rs`, seven tests, which did not compile.
- **2315-E14, `aform`** (ADR 6542), **premise held**: `aform::Refusal` is an enum of eighteen
  variants over `format`, `keystroke`, `validate`, `calculate`, `print_date` and `printf`, each
  sentence kept. A number is kept as the script gave it, so the enum is `PartialEq` alone.
  `sentence()` is gone and `pdf-script`'s callers say the `Display`. Failing first:
  `forms_suite`'s `a_refused_call_is_its_variant_in_the_sentence_it_said`, which did not compile;
  the trigger test now matches its variant. `xfa::calculate` is left (below).
- Teaching: seven stages re-read whole (PDF/A 1; form 2, 4 and 6; signature 3 and 5; text 5).
  None describes these errors' types, so nothing was false; all seven stamped.

No owner audit file edited. No ledger row moved (no clause's reading changed);
`expected-failures-current.json` unchanged, its list already empty.

**Gates.** `final.sh` (`-p pdf-model -p pdf-script -p pdf-script-worker -p pdf-archive-convert -p
viewer-host -p viewer-ffi -p viewer-gtk -p viewer-qt -p viewer-ui -p viewer-confined -p
viewer-device -p viewer-accessibility`, with `audit-diff`, `pdf-model`'s `corpus`,
`raster_golden` and `drawn_while_read` at the gates profile, and `fuzz`), one run on the final
source, its stamps equal: fmt, clippy, bins, windows 0; nextest 0 (6218 passed, 57 skipped;
failed 0, expected 0); audit-diff, doc, `corpus`, `raster_golden`, `drawn_while_read` and fuzz 0;
conf 100 on this record's Gates line alone, and `records` 0 once written.

**Left, in order.** (1) E14's rest: `xfa::calculate`'s `path`, `resolve`, `value` and `set`,
`calculate/event.rs`, `activate.rs`'s `outcome`, and `xfa/redaction.rs`'s check. (2) Q067's E15
to E17. (3) `Backing::commit_over` answering the key it wrote (ADR 6509). (4) Round 2788's
candidate finding: `current_in` rebuilds a dead worker's generation as `Provenance::Foreign`.
