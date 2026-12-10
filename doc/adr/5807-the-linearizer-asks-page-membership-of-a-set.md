# 5807 — The linearizer asks page membership of a set; its per-page closures are the hint table's

Session 2700. Status: **accepted** and **built** in part, **argued** in part. Context: ISO 32000-2
Annex F (§F.3, Table F.4 item 4), CLAUDE.md principle 3; review 2490 finding N13.
Code: `crates/pdf-syntax/src/linearize.rs` (`push_down`, `thread_beads`).

## Decision

1. **Built**: `push_down` and `thread_beads` ask page membership of a `BTreeSet` and collect a
   page's beads in a `BTreeMap`, where a list made each O(pages) per ancestor or bead (O(P^2)).
2. **Argued**: each page's closure is kept and walked once per page because Table F.4's per-page
   entry lists "(One item for each shared object referenced from the page) A shared object
   identifier". Walking a page's shared closure is the size of that page's own hint entry, which the
   writer emits anyway; a document-wide visited set would lose the per-page list the format
   demands. Grouping a multi-object resource into one shared object group (§F.4.3 permits it where
   one member alone is referenced from outside) would shrink both, and is an optimisation of the
   output, not a bound.

## Consequences

- The writer's time is linear in its output for the page-membership questions; no new test, the
  existing linearizer tests hold the behaviour.
