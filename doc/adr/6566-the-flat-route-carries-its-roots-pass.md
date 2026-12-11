# 6566 — The flat route carries its root's pass

Session 2795. Status: **accepted**. Context: CLAUDE.md principle 1; review 2315 finding E17; ADR 0020
(a child renders into a plan of its own). Code: `raster/crates/raster-gpu/src/compose.rs`,
`compose/draw.rs`, `device/record.rs`. Test: `compose::draw::tests::a_run_holding_a_child_composite_is_no_pass`.

## Context

`compose::run_ops` unboxed a slice of a plan's ops for one pass and met a child's composite with
`unreachable!("a draw run contains no child composites")`. Two callers leaned on that: the plan loop,
which scanned for the run's end with a `matches!` of its own, and the device's flat route, which handed
it the whole root on the strength of `is_flat` — a check of layers and masks that never looked at the
root's ops. The branch held only while the encoder never put a child in a root with no layers. The
premise held. Failing first: the new test did not compile, since `run_ops` answered a `Vec`.

## Decision

The state is made unrepresentable rather than refused.

- **`RunOp::of`** unboxes one op and answers `None` for a child's composite; `run_ops` collects it, so a
  slice holding a child is `None`.
- **The plan loop builds its run from `RunOp::of`**: the run ends at the first op that does not unbox,
  so no second scan has to agree with the conversion.
- **`Route::Flat` holds the root's ops as its pass**, made by `Executor::flat_root` — no layers, no
  masks, and every root op unboxed — and asked only for a whole frame. A root with a
  child among its ops is not flat by construction and takes the layered route. `Route` is no longer
  `Copy`; nothing copied it.

**What stays.** `encode/function.rs` and `encode/rare.rs`'s two `unreachable!`s (the finding's
others) and `winding/passes.rs`'s are outside `compose/` and are left for a round that may take them.

## Consequences

- No `unreachable!` is left under `compose/`.
- The flat route costs what it cost: the conversion runs once, for a whole frame, where `run_ops` ran.
