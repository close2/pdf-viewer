# 5881 — The `/Parent` climb stops at its first repeat

Session 2709. Status: **accepted** and **built**. Context: ISO 32000-2 §7.7.3.2, §7.7.3.4; review 2497
finding D04 (round 2705's caveat: the copy half was fixed, the climb was bounded by depth only); ADR
3541 (`closes_a_cycle`).
Code: `crates/pdf-model/src/page.rs` (`Pages::get`, the recovered branch).
Test: `pdf-model` `syntax_suite` `shared_values::a_self_parented_pages_climb_stops_at_the_cycle`.

## Decision

The climb keeps the object numbers it has passed through, the page's own first, and stops at the first
`/Parent` reference already among them, logging `PAGE_TREE_CYCLE` (§7.7.3.2's tree cannot state one)
with every ancestor read. A self-parented page cost 1 024 steps and was logged as a climb cut short by
this reader's depth bound, which it was not; it now costs one step and is logged as what it is.
`MAX_TREE_DEPTH` stays for a chain of distinct nodes.
