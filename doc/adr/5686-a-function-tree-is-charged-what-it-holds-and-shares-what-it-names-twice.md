# 5686 — A function tree is charged what it holds, and builds a member it names twice once

Session 2685. Status: **accepted** and **built**. Supersedes, for what the function budget counts,
ADR 0261's reading that `MAX_FUNCTIONS` prices a tree. Context: ISO 32000-2 §7.10.2, §7.10.4,
§7.10.5, CLAUDE.md principle 3; review 2495 finding L02, review 2498's R05.
Code: `crates/pdf-colour/src/function.rs` (`Budget`, `MAX_HELD_VALUES`, `FUNCTION_TREE_VALUES`,
`Kind::Sampled(Arc<Sampled>)`, `Kind::Stitching`'s `Arc<[Function]>`). Tests: `pdf-model`
`tests/hostile_functions.rs`'s `a_member_named_many_times_is_built_once` and
`a_tree_holding_more_than_the_bound_is_refused_by_name`.

## Context

The function budget counted functions (4096 a tree) and priced them at `size_of::<Function>()`. A
type 0 function's samples and spline coefficients, and a type 4 program, are their own allocations,
up to 32 MiB for one type 0 function. A type 3 function naming one such stream 4095 times built 4095
copies, about 64 GiB, from a few kilobytes of file. `parse_group` had the same shape.

## Decision

1. **The tree is charged in held values** — samples, spline coefficients and instructions, one each
   — against `MAX_HELD_VALUES` (2^23) per root, before each table is reserved. 2^23 is what the
   largest single function the parser admits holds under `/Order 3` (2^22 samples and 2^22
   coefficients), so every function that parses alone still parses as a tree's only table.
   Past it the cut is recorded on the document (`colour/function-tree-values`) and the tree refused.
2. **A member named by reference is built once per root and shared.** The budget keeps each function
   built from an indirect object; a second reference clones it, and a clone shares its tables
   (`Arc`). It still counts one function against `MAX_FUNCTIONS`, which keeps that bound on the tree's
   breadth.

## Consequences

- `Function::held_values` counts a shared member once per reference, so the shading memo and the
  saved-state charge over-count a tree that shares; over-counting declines a memo entry, never a
  colour.
- A shared type 4 member shares its fault cell, so a fault one reference meets is the function's.
