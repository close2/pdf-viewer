# 2434 — The memo budget is the host's, and a file keyed on no identifier is not updated in place

Round 2434, in the worktree `pdf-viewer-lane5`, on main at `84d13ca99`. It built the work two
owner answers owed, `doc/questions/A1283` (option 3) and `A1223` (option 1). ADRs 4171 and 4172.

- **The document memo's budget is a host setting** (ADR 4171). `FontCache::set_memo_budget`
  shares an `Arc<AtomicUsize>` with the memo, so a setting reaches a memo made before or after
  it; a lowered budget evicts at once, zero admits nothing. `Command::MemoBudget` reaches every
  open document and, through `Viewer::adopt`, every later one; it crosses the confined wire
  (code 61). Every window reads `--document-memo <MiB>` through `ReaderWords`, which sends the
  command seventh; the C ABI has `QUORRA_READER_DOCUMENT_MEMO` and `quorra_document_memo`, and
  the C# interop both. `MEMO_BUDGET` (64 MiB) stays the default. Tests:
  `document_memo.rs::the_memo_budget_is_sixty_four_mib_until_a_host_sets_another`,
  `a_lowered_memo_budget_evicts_sooner`, `a_memo_budget_of_zero_holds_nothing`;
  `viewer.rs::the_memo_budget_reaches_every_open_document_and_every_later_one`;
  `reader.rs::the_document_memo_word_sets_the_budget_in_mebibytes`;
  `settings.rs::the_document_memo_crosses_the_settings_boundary`; the confined round trip; the C
  program sends it.
- **An update into a revision 2 to 4 file with no `/ID` is refused by name** (ADR 4172, review
  2334's P01). `write::UpdateError::UnstatedIdentifier`, decided by
  `Document::key_hashed_no_identifier` at key derivation; the sentence points to a copy
  encrypted afresh (`Protect`). Test
  `encryption_fixtures.rs::an_update_into_a_file_keyed_on_no_identifier_is_refused_by_name`, red on
  main (`left: None`, revision 2: the update was written), with an identified control that saves
  and reopens.

Ledger: §7.6.4.3.2 and §7.5.6 were `implemented` and stay so, the new test on both and the
refusal in §7.6.4.3.2's note; §7.5.5 stays `departed`.

Left: no window offers the fresh-copy save from the refusal; no settings page sets the memo word.

**Gates.** Over `-p pdf-syntax -p pdf-model -p viewer-core -p viewer-host -p viewer-confined -p
viewer-ffi -p viewer-ui`: fmt exit 0; clippy `-D warnings --all-targets` exit 0; `cargo build -p
pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` under `xvfb-run -a` 5414 run, 4 failed —
the C ABI's three agreement gates (entry-point counts, the C# interop) — fixed and re-run green, so
nothing against `expected-failures-current.json`; rustdoc `-D warnings --document-private-items`
exit 0; `cd fuzz && cargo check --bins` exit 0; launch exit 0, 37 figures banded, 0 outside; turn
exit 101 with 24 judged and 1 outside, re-run whole at once: 36 judged, 0 outside, the
`shared-resources.pdf` rows inside; `cargo test -p conformance --no-fail-fast` exit 0.
