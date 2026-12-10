# 5646 — A page tree walk enters each node once and counts every entry

Session 2680. Status: **accepted**. Context: review 2500 finding W12; ISO 32000-2 §7.7.3.2.

## Context

`archive::page_tree::walk` (behind `optimize`, `redact` and the conversion's refusals) and
`update::leaves_under` walk `/Kids` under a depth bound and a node budget. Both counted a node
only where it read as a dictionary. The premise holds, and is sharper than the finding put it: a
root of `k` references to one node `X`, `X` holding `m` references to no object, spends almost
none of the budget, and `walk` re-entered `X` `k` times, resolving its `m` entries twice each time
(`restatable`, then `child`) — `k × m` from a file of `k + m` references.

## Decision

`walk` keeps the nodes it entered and enters each once: both of its refusals are a property of one
node, so a second visit has nothing new to say. It counts every `/Kids` entry it examines against
`MAX_NODES_VISITED` and stops its loop when that is spent, and a node's array is classified once
per distinct object it names. `leaves_under` keeps its reading without a visited set — it must
count what a reader counts, a node reached twice counted twice — but every call now spends the
budget, a dictionary or not, so the calls are bounded by it.

## Consequences

`page_tree::tests::a_node_named_many_times_is_walked_once` counts `1 + k + m` examinations where
there were `k × m`; `update::tests::every_entry_the_count_reads_is_counted` counts every call.
`pdf_model::count_leaves` filters entries naming no node before it counts them; whether the same
shape costs it `k × m` is the model's lane to read.
