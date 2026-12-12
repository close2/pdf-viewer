# 6637 — One restriction grammar, and a level per operation in every tool

Session 2804. Status: **accepted**. Context: CLAUDE.md principle 3 (*A document's restrictions are the
reader's to set*); review 2316 finding R12; ADRs 0604, 0803, 0874, 1144, 6615. Code:
`crates/pdf-model/src/restriction.rs` (`Operation::ALL`, `Operation::word`, `Operation::named`,
`read_levels`, `ListError`), `crates/pdf-transform/src/lib.rs` (`Policy`),
`crates/quorra-transform/src/bin/quorra-transform.rs` (`policy`, `ask_before_the_operation`),
`crates/viewer-host/src/policy.rs` (`restrictions`), `crates/viewer-core/src/command.rs`
(`RestrictionPolicy`), `crates/pdf-vfs/src/wire.rs`, `crates/pdf-vfs/src/worker.rs`.
Tests: `verbs::restrictions_are_a_level_per_operation` (quorra-transform);
`restriction::tests::a_restriction_list_is_pairs_or_a_bare_level_for_every_operation`,
`a_restriction_list_refuses_each_wrong_word_by_name`, `every_operation_has_one_word_that_names_it`
(pdf-model); `wire::tests::an_open_frame_carries_every_ceiling_and_the_policy` (pdf-vfs).

## Context

`--restrictions` took `operation:level` pairs in every window (ADR 1144) and one level for every
operation in `quorra-transform`, whose `policy` read `Level::parse` into a `Policy` of one `Level`.
The premise held. Failing first: `--restrictions=copy:on,assemble:off attachments … --save-all` on a
document whose Table 22 bits 5 and 11 are clear exited 1, "--restrictions takes off, on, ask or
warn, not \"copy:on,assemble:off\"", where 4 was wanted.

## Decision

- **The grammar and its words are `pdf_model::restriction`'s**, the one crate every reader of the
  flag reaches (ADR 6615's last consequence): `Operation::ALL`, the order `RestrictionPolicy` already
  enumerated; `Operation::word` and `Operation::named`, the words it already used; and `read_levels`,
  which reads a list into the `(operation, level)` pairs it sets, in order. `viewer_host::restrictions`
  and the batch tool's `policy` each fold those pairs onto their own policy, and
  `RestrictionPolicy::{OPERATIONS, word, operation_named}` delegate, so the confined wire, the C ABI
  and a command line still enumerate one order.
- **A bare level stays, because ADR 1144 §5 already has it**: "a bare `--restrictions=on` is all six,
  which is `pdf-transform`'s existing spelling". `read_levels` expands it to every operation, which is
  what `RestrictionPolicy::uniform` did in a window. **No word is added.** `extract`, the review's
  spelling of bit 5, is refused by name: the operation's word is `copy` in every window, and a second
  word for one meaning is what ADR 0604 forbids.
- **Every refusal by name**: `ListError::Empty`, `NotALevel` and `NotAnOperation`, each sentence
  naming the word and the words that would have been right. The batch tool puts `--restrictions: ` in
  front and exits 1; a window maps each to `SettingError`'s variant of the same meaning, whose
  sentences are unchanged.
- **`pdf_transform::Policy` holds a level per operation**, a field per operation with exhaustive
  `level` and `with`, so an operation added to the enumeration fails to compile there rather than
  falling to a default. `Policy::uniform` is what a bare level and the old one-field constructions
  become, `Default` is `uniform(Off)`, and `open_and_consult` asks the plan's operation's own level.
  A `yes` on the terminal lowers that operation, not the run.
- **`pdf-vfs` carries the whole policy.** Its open frame writes one level byte per operation in
  `Operation::ALL`'s order, and its worker threads a `Policy` where it threaded a `Level`; a consent
  is `Policy::uniform(Off)`, as it was `Level::Off`.

## Consequences

- `quorra-print` (`print-windows`) still takes one level for Table 22's bits 3 and 12 and ADR 4337's
  losses. Its bare level means what the grammar's bare level means; a pair is refused there. Taking
  the list needs what this decision does not make — which operation's level answers a loss, which is
  not one of Table 22's subjects — and is left by name. **Answered by ADR 7045** (`doc/questions/A2312`):
  `quorra-print` takes the list, and a loss's level is a key of its own, `losses:<level>`, which
  no other host accepts; absent, a silent job refuses a loss.
- `Refusal::Restricted` still says "--restrictions is on": under a list, the level that is on is the
  refused operation's, which the sentence's operation names.
