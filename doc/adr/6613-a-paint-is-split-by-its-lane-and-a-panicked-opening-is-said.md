# 6613 — A paint is split by its lane, the winding texture keeps what it inserts, and a panicked opening is said

Session 2801. Status: **accepted**. Context: CLAUDE.md principle 1; review 2315 finding E17 (the rest after
ADR 6566); ADR 0564 (a window with no document says why and stays up). Code:
`raster/crates/raster-gpu/src/encode/{rare,function,fill,stroke}.rs`, `winding/passes.rs`;
`crates/viewer-ui/src/bin/quorra/window.rs`. Tests: `encode::rare::tests::a_paint_is_split_once_by_the_lane_that_draws_it`,
`winding::passes::tests::a_replacement_covers_the_pane_and_the_texture_it_replaces`,
`window::headless::a_panic_opening_the_document_is_said_and_the_window_stays_up`.

## Context

Three `unreachable!`s in `raster-gpu` held only while their callers matched first: `function_geometry`
took a whole `Paint` and refused every variant but `Function`; `rare_paint` took a whole `Paint` and
refused `Solid`; `WindingTexture::view_for` assigned `held` on one branch and then matched it for a
`None` it had just ruled out. `quorra`'s window joined the thread opening the document with `.expect`,
so a panic on that thread became a second panic at the join wherever unwinding is on (`panic =
"abort"` makes the first one end the process in release). Every premise held.

## Decision

The type carries the invariant where it can; the one failure that can happen is a refusal with a handler.

- **`PaintLane`** splits a `Paint` once, where a command's paint is first read: `Solid(Color)` for the
  instance lanes, `Rare(NonSolid)` for the rest. `NonSolid` is `Paint` less its `Solid` arm, and its
  `Function` arm holds a **`FunctionPaint`** — the five fields whole. `rare_paint` takes a `NonSolid`
  and `function_geometry` a `FunctionPaint`, so neither has an arm to refuse. `encode_fill`'s solid arm
  moved into `fill_solid_lanes`, which takes the `SolidFill` the arm already built.
- **`view_for`** takes the held texture, keeps it where it covers the pane and otherwise makes one at
  `covering`'s extent, and answers through `Option::insert`, which returns the place it filled.
- **The opening's join** has two arms: the document taken in (`take_in`, the former body), or
  `say_the_opening_stopped`: the bar and the drawing ahead dropped, `viewer_host::cannot_open`'s
  sentence with `OPENING_STOPPED` printed and held in `App::refused`, and the window left up with the
  viewer it was made with, as ADR 0564's open the core refused is.

## Consequences

- No `unreachable!` is left in `raster-gpu`'s non-test code. Failing first: the headless test panicked
  at the old join (`window.rs:1086`); the two `raster-gpu` tests did not compile against the old types,
  and no input could reach the three branches, so the instrument that saw them is `clippy::unreachable`
  (ADR 6614's census lists all three on main).
- The toolkit windows' join (`viewer_host::native_window`) already answered a panicked opening by
  opening the document on the window's thread; `quorra` says it instead, because a reopening on the
  event loop's thread would meet the same defect there.
