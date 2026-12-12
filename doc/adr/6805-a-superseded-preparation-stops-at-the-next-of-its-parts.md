# 6805 — A superseded preparation stops at the next of its parts

Session 2825. Status: **accepted**. Context: CLAUDE.md principle 3 (the confined worker's
address-space budget) and principle 2 (no work nobody will use); review 2317 finding C08; ADRs 1543,
6695. Code: `crates/viewer-core/src/open.rs` (`Preparation::run`, `Preparation::stopper`,
`PreparationStop`, `Prepared`), `crates/viewer-core/src/open/deferred.rs` (`Open::prepared`),
`crates/viewer-confined/src/worker.rs` (`Preparing::start`, `Preparing::look`). Tests:
`open::tests::a_preparation_stopped_after_its_outline_reads_nothing_more`,
`tests/preparation.rs`'s `a_preparation_stopped_before_it_runs_reads_nothing`,
`worker::tests::a_superseded_preparation_stops_and_the_next_is_prepared_after_it`.

## Context

ADR 6695 bounded the confined worker's preparation stacks at one and left C08's last clause by
name: a preparation whose answer the worker has dropped — the next document opened — read on to its
end, and the next document lost its background read because one preparation was still running. A
thread cannot be stopped from outside; the work has to look at a flag. The premise held: `run` had
no flag. Failing first: the three tests did not compile (`stopper`, `read_parts`, `Preparing::stop`).

## Decision

- **`Preparation` carries a `PreparationStop`** (an `Arc<AtomicBool>`), handed out by
  `Preparation::stopper`. `run` looks at it before each of its three parts — §12.3.3's outline read,
  §7.7.3's page tree placed, the outline's items grouped by page — so after it is raised the part
  under way ends and none after it begins.
- **The stated bound is the part under way**, which `pdf-model` already bounds: 2¹⁶ outline items
  (`MAX_ITEMS`), 2²⁰ page-tree nodes visited (`MAX_NODES_VISITED`). Looking inside those walks
  would thread a flag through `pdf-model`'s public functions for a part the budgets already end.
- **What was read before the stop is handed back**: `Prepared`'s three parts are each `Option`, and
  `Open::prepared` fills only those present; the rest is read at first use, as for a host that never
  prepared. A preparation nobody stops runs as before, so the hosts that never raise it are unchanged.
- **The confined worker raises it** where `Preparing::start` drops an earlier answer, and remembers
  that a document waits; `Preparing::look`, at the next frame after the earlier thread ends, starts
  the preparation of the document then in front. Still one preparation at a time (ADR 6695).

## Consequences

- A document opened while the previous one's outline is read is prepared in the background once the
  previous preparation's current part ends, rather than read in full on first use.
- The windowed hosts (`quorra`, GTK, Qt, the C ABI) replace their answer on a reopen without raising
  the flag; they run without an address-space ceiling, and raising it there is left by name.
