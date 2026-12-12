# 7045 — `quorra-print` takes the restriction list, and a loss has a key of its own

Session 2855. Status: **accepted**. Owner's answer: `doc/questions/A2312` (option (a) of `Q2312`). Context:
CLAUDE.md principle 3 (*A document's restrictions are the reader's to set*); RFC 0017 §§0 and 4.2; ADRs 4337
(point 5), 4512, 4797, 6637. Code: `crates/print-windows/src/bin/quorra-print/options.rs` (`LOSSES`,
`restrictions`, `USAGE`), `crates/print-windows/src/job/mod.rs` (`PrintJob::set_restriction_list`,
`set_restrictions`), `crates/print-windows/src/job/steps.rs` (`restrict`, `decide`),
`crates/print-windows/src/job/carried.rs` (the settings' `operations` and `losses`). Tests:
`options::tests::the_losses_key_sets_a_losses_level_and_no_operations`,
`a_bare_level_sets_the_losses_with_the_rest_and_a_later_entry_wins`,
`a_wrong_restriction_word_is_named_and_the_grammar_does_not_know_losses`,
`the_usage_names_the_restriction_list_and_the_losses_key`; `quorra_print::a_loss_is_answered_by_the_losses_key_and_by_no_operation`;
`carried::tests::every_setting_crosses_and_reads_back_as_itself`.

## Context

ADR 6637 put one restriction grammar in every tool and left `quorra-print` on one level, because that level
answered two things: Table 22's bits 3 and 12 and ADR 4337 point 5's losses — an annotation a printed page
would leave out. A loss is not one of Table 22's subjects, so which operation's level should answer it was
the owner's printing rule.

## Decision

The owner chose a key of its own. `--restrictions=` takes ADR 6637's list, and beside the thirteen operations
`quorra-print` reads `losses:<level>`. A bare level sets every operation and the losses with them, which is
what the one level meant before. With no level for losses, nothing is stated, and a silent job refuses a loss
(ADR 4337 point 5, ADR 4512). The entries fold left to right, a later one over an earlier one, as every window
folds the list. So `on,losses:off` holds the document's bits and prints a page missing a mark, and
`losses:on,warn` warns.

No operation's level lifts the guard. A list written to lift a document's `/P` bits, such as
`print:off,print-quality:off`, still refuses a loss. The loss is the reader's own protection against the
pdfium defect ADR 4337 exists for, not the document's restriction.

The key is this tool's alone. `pdf_model::restriction::read_levels` does not know the word, so every other
host refuses it as an unknown operation, and `quorra-print` reads it before it hands each other entry to the
grammar. The windows keep `--print-losses=` (ADR 4797). The job carries the operations and the losses as two
settings, and the confined worker's wire carries both.

## Consequences

- `PrintJob::set_restrictions` keeps its one-level meaning, the grammar's bare level, for a library caller and
  for the C setter `quorra_print_job_set_restrictions` (`viewer-ffi`), which is unchanged: the window is now
  given every operation at that level, and a print job asks only bits 3 and 12 of it.
  `set_restriction_list` is the list's setter. A C setter for the list is not built.
- A refusal for a loss names `--restrictions=losses:warn` as the way to print it.
- The windows' tests for the list do not change: no other host accepts the key.
