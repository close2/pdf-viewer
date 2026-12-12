# 2855 — `quorra-print` takes the restriction list with a `losses` key; C07 closed on the owner's word

2026-12-12, `pdf-viewer-lane6`, `round-2855` on `main` `c34601bfd`, the audit lane. Two owner answers, both
option (a).

**A2312 (ADR 7045).** `quorra-print`'s `--restrictions=` now takes ADR 6637's list. Beside the thirteen
operations it reads `losses:<level>`, the level for ADR 4337 point 5's losses. A bare level sets every
operation and the losses. Entries fold left to right. With no losses level, a silent job refuses a loss, as
before. The key is read in `options.rs` (`LOSSES`, `restrictions`) before each other entry goes to
`pdf_model::restriction::read_levels`. That grammar does not know the word, so every other host refuses it
unchanged. The job holds `operations` and `losses` apart (`PrintJob::set_restriction_list`).
`set_restrictions` keeps the bare-level meaning for the library and for `viewer-ffi`'s C setter. The
confined worker's wire carries both settings. A refusal for a loss now names
`--restrictions=losses:warn`. The usage text, RFC 0017 §4.2's row and ADR 6637's first consequence were
brought current. Tests: four parser tests in `options.rs` (each level, absent, operations only, a bare
level, a repeated key, order, wrong words, and the grammar refusing `losses`), the usage text, and
`quorra_print::a_loss_is_answered_by_the_losses_key_and_by_no_operation` (the binary on a page with a
named loss). The wire round trip test now carries both settings. Every one of these runs on Linux: the
parser, the job and `--dry-run` are portable. The confined worker's crossing on Windows
(`--confined`, the AppContainer) is reached only by CI's Windows job; the Windows lint checks it compiles.

**A2326 (ADR 7046).** Finding 2317-C07 is closed as answered. `MAX_ABANDONED`'s comment now states the
bound as the answer takes it: `MAX_ABANDONED - 1` plus the callers waiting at once, at most the pool's
width, bounded by the machine, not the document; the sandboxed path as the exact one. Nothing was built.

**Scope of the gates.** The `-p` set is `print-windows`, its reverse dependency `viewer-ffi`, and
`pdf-sandbox`. The `pdf-sandbox` edit is one doc comment and changes no item, so its reverse dependencies
(nearly the workspace) were not retested. Its rustdoc is in the run. No ledger row moves: no clause was
touched. No stamped teaching stage rests on these files (the stamp check passed before the run).

**Gates.** `final.sh` on the final source (the stamp did not move): fmt 0, clippy 0, bins 0, windows 0,
nextest 0 (394 run, 394 passed; `audit-diff`: failed 0, expected 0), doc 0, fuzz 0, conformance 100 (539
of 540, only this paragraph's placeholder). Rerun on this record alone: conformance 0.

**Left, in order.** (1) A C setter for the list beside `quorra_print_job_set_restrictions`, if a C
caller asks for one. Nothing else from these two answers.
