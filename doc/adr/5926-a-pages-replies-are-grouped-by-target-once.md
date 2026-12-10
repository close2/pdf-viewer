# 5926 — A page's replies are grouped by target once

Session 2715. Status: **accepted** and **built**. Context: ISO 32000-2 §12.5.6.3, Tables 172 and 175;
review 2496 finding B14, gathered by review 2498's R08.
Code: `crates/pdf-model/src/annotation_state.rs` (`states`, `Kept`).
Test: `pdf-model` `syntax_suite` `hostile_scans::a_long_chain_of_replies_is_walked_once`.

## Decision

`states` groups the page's `Text` replies by their `/IRT` target into a map once, each target's
replies in the page's order, and its breadth-first walk reads each reply once. The kept states are
indexed by (user, model), so a later state replaces an earlier one without a search. A chain of R
replies was R² comparisons in the walk and R² in the record; a chain of 200 000, each from its own
user, was past a 10 s bound on `main` and is 2.5 s here, nearly all of it opening the file. The order
of the answer, and which state supersedes which, is unchanged. `StateModel` derives `Hash` for the key.
