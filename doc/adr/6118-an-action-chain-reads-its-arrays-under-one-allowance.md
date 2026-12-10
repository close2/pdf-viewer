# 6118 — An action chain reads its arrays under one allowance

Session 2739. Status: **accepted** and **built**. Context: ISO 32000-2 §12.6.2, Tables 214, 217,
239 and 241; CLAUDE.md principle 3; review 2497 finding D07, review 2498 R06 (its scope shape) and
construction C6 (ADR 4394). Code: `crates/pdf-model/src/action.rs` (`Walk::entries`,
`stated_entries`), `repair.rs` (`ACTION_ARRAY_ENTRIES`). Test: `pdf-model` `syntax_suite`
`hostile_walks::a_shared_array_named_by_every_action_of_a_chain_is_read_under_one_allowance`.

## Context

`action::read` flattens an action and its `/Next` tree under `MAX_ACTIONS` (256) and
`MAX_VISITS` (1024). Both count actions. Each `SetOCGState`, `Hide`, `ResetForm` and `SubmitForm`
then builds a list as long as the array it names, and one indirect array may be named by every
action of the chain, so a page-open chain of 255 actions sharing a `/State` of 2^20 references
builds 2.7×10^8 changes, about 4 GiB, from a 6 MB file, on page one's open. The bound's scope was
the action; the unit the attacker repeats is the walk. Plant on the old walk: 255 actions over a
`/State` of 2^17 entries aborted the test's child at its 256 MiB counted ceiling.

## Decision

1. **The walk holds one `Allowance` of array entries**, `model/action-array-entries`, of
   `WALK_ENTRIES` (2^20, the owner's figure for one host-side walk, A1743).
2. **Each action is charged its array's length before it is read** (`stated_entries`: `/State`,
   `/T`, `/Fields`), so nothing is built past the bound. The arrays are `Arc`-shared values, so
   asking their length costs nothing.
3. **An action the allowance cannot carry is not performed, and the walk ends there**, its cut
   recorded on the document. Performing half the changes a `SetOCGState` names, or resetting half
   the fields, is no action the file stated; the actions before it are performed in order, as
   `MAX_ACTIONS` already leaves a chain cut in order.

## Consequences

- A chain's arrays may total a million entries, far past any real document's actions, while the
  attack is bounded at a few tens of mebibytes.
- Actions that read no array of the file's length are charged nothing.
