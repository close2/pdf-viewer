# 5007 — The confined GTK window draws marks on the processor, and the device lane is owed

Session 2600. Status: **superseded by ADR 5023**, which carries the marks to the device. ADRs 2049, 2070, 0725, 5005;
`CLAUDE.md` principle 2.

## Context

Principle 2: page one goes to the graphics device by default. The in-process GTK window does that
through `viewer_device::renderer::ReadBack`, a `viewer_host::drawing::PageLane` whose `offer` takes a
`viewer_core::RenderRequest`. A confined host cannot hold one: the `RenderToken` inside it is minted
by the viewer on the far side of the pipe, which is why `viewer_host::DrawRequest` exists. The lane
reads only the request's page, document, ink, list and target, so it can be made generic over
`DrawRequest` — but that changes `PageLane`, `Handed` and `ReadBack` in two crates the Qt and C windows
build on, and this round's change is the GTK window's.

## Decision

`ConfinedWindow` draws the marks arm on `render-cpu`'s interruptible thread. That is the right lane
for one property this window must have — Escape takes the draw back (ADR 0650), which the device's
read-back does not (ADR 0729: quorra has no interrupt) — and the wrong one for principle 2's default.
The switch is off by default (ADR 5005), so **no default launch moves off the device**; a reader who
asks for `--confined` gets the processor and is told so in the module's documentation.

## Consequences

The first item `doc/todo/15` leaves for this window: `ReadBack` and `PageLane` generic over
`DrawRequest`, with the request's ink carried by the trait, then the confined window offering its
marks to the lane before the drawing thread as `Host::needs_render` does.
