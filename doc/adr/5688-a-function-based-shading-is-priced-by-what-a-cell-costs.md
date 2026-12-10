# 5688 — A function-based shading's lattice is priced by what a cell costs

Session 2685. Status: **accepted** and **built**. Context: ISO 32000-2 §8.7.4.5.2 (Type 1
shadings), §10.7.3, §7.10, CLAUDE.md principles 2 and 3; review 2495 finding L04. Code:
`crates/pdf-colour/src/shading.rs` (`MAX_SHADING_STEPS`, `cell_cost`, `cells_within_budget`,
`FunctionColours::cell_cost`), `crates/pdf-colour/src/function.rs` (`Function::evaluation_cost`,
`postscript_cost`), `crates/pdf-colour/src/colour.rs` (`ColourSpace::evaluation_cost`). Test:
`pdf-model` `tests/hostile_functions.rs`'s
`a_costly_function_based_shading_is_answered_on_a_coarser_lattice`.

## Context

A Type 1 shading evaluates its functions and converts the colour once per lattice cell, up to
`MAX_FUNCTION_CELLS` (2^22) cells. Nothing priced a cell. A type 4 program can run 2^16 instructions,
and a `roll` or `copy` moves up to the whole 1000-slot stack, so one program a few kilobytes long was
about 2 × 10^7 slot moves a cell: hours of processor time for one shading. The device path sends
exactly the longest programs to the processor.

## Decision

1. **Each function states an upper bound on one evaluation** (`Function::evaluation_cost`): 2^k
   corners for a type 0 function (ADR 5685), one step an instruction for a type 4 program, since its
   jumps run forward, with `copy` and `roll` priced at the deepest the stack can be where they stand,
   and the costliest subfunction for a type 3. A colour space adds its tint transforms
   (`ColourSpace::evaluation_cost`). A cell costs every function of the group plus the space, times
   the filter's 16 sub-cells under `/AntiAlias`.
2. **A request is held to `MAX_SHADING_STEPS` (2^31) steps** by the same halving the cell bound
   uses: both axes halved until cells × cost fits. §10.7.3 states the permission: "each output device
   may have internal limits". The shading is drawn coarser, never refused. 2^31 is a request at the
   cell bound for a function of 512 steps a cell; a producer's gradient program is tens.
3. **No deadline per row.** The price bounds the work before it starts, and the lattice it chooses is
   a function of the file and the request alone, so a raster does not depend on the machine's load.
   A deadline would make it depend on that.

## Consequences

- A shading of an ordinary function at an ordinary resolution draws as before. One whose program is
  costly, or which asks for `/AntiAlias` at the cell bound, is drawn on a coarser lattice, unreported,
  as a lattice at the cell bound already was.
