# 5022 — A witness whose defect is a cost in steps keeps its processor bound

Session 2602. Status: **accepted**. ADRs 5021, 4990, 4455 to 4462, 4325; reviews 2496 and 2497.

## Context

ADR 5021 makes the B01 witnesses' processor bound a hang guard, because their defect is bytes. The
same sweep (`grep -rn "Bounds::new"`) finds witnesses whose defect is a walk repeated: review 2496's
B02 (a nameless `/Fields` tree named twice a level, 2^100 paths), B06 (10^12 label comparisons),
B09 (a field table rebuilt per question); review 2497's D03 (a page tree found by scanning, once
per `Pages::new`), D08 (a role map resolved per element) and D09 (a structure tree walked per Tab);
the nesting cut of `deeply_nested_unnamed_fields_…`; and `hostile_walks.rs`'s ported walks. Each
fixed version does the same work as the defect less the repetition, so nothing is held that a
counting allocator could tell apart, and the code keeps no counter of its walks to read.

## Decision

These keep their processor bounds, which are the claim: the repetition costs a factor of a
thousand or more (B02 and B06 never end), and D09's — about five against the walk once — is the
narrowest. Processor time is the child's own, read from `/proc/self/stat`, so time-sharing alone
does not charge it: eight copies of each pinned to one processor (`taskset -c 30`) all passed, 8 of
8 for each and 40 of 40 for the five walks. What a loaded machine does charge — cache and memory
bandwidth taken by other processes, reclaim under memory pressure — is what stretched `viewer-qt`'s
B01 witness tenfold, and a witness whose claim is time stays exposed to it; the remedy, where one
fails on load, is a count of the walks a test can read, not a wider bound.

## Consequences

`tools/conformance/tests/hostile_shapes.rs`'s fifty-millisecond bound is the harness's own claim
(a body that spins past its bound is named), and stays. Wall-clock assertions outside the harness
(`grep -rn "elapsed() <" crates/*/tests crates/*/src`) are not swept here; the record lists them.
