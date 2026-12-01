# 4203 — Every form is decided once, whatever its depth

Session 2442. Status: **accepted and built**. Amends ADR 4167 (its second "What is left" item) and the
recursion of ADR 4075's scan. Code: `pdf-model`'s `content/markless.rs` (`Interpreter::decide`,
`Interpreter::enter`, `Frame`, `Walk`, `Scanned`). Tests: `tests/hostile_budgets.rs`
(`a_fan_out_of_forms_deeper_than_the_depth_bound_is_read_once_at_each_depth`,
`a_fan_out_that_paints_behind_a_disjoint_clip_deeper_than_the_bound_is_read_once_at_each_depth`).

## Context

`decide` scanned a form and, at each `Do` of a form, asked `decide` again one level down. To keep its
own recursion as bounded as the interpreter's, it stopped past `MAX_FORM_DEPTH` and answered no
without remembering it. A no is safe for one form, since a no means the form is read. But the no
propagated up: every form above the cut-off answered no too, and was remembered so. A fan-out of
`/F Do /F Do` a hundred distinct forms deep was therefore read at every one of its 2^64 paths to the
bound. On main the hundred-level test was killed at 90 s, and so was the same fan-out painting
behind a disjoint clip.

The cut-off is a cap the scan chose for itself. The specification asks nothing of it: whether a
form marks depends on every form it reaches, however deep, and `MAX_FORM_DEPTH` (ADR 0793) bounds
a reading's stack, not what may be known about the forms below it.

## Decision

**The scan is split from the walk.** `scan` reads one stream's own operators and returns the forms
its `Do`s invoke, with their dictionaries checked as before. It asks nothing of them. `decide` walks
those forms depth first on a stack of `Frame`s held on the heap. So the walk's depth costs memory
in proportion to the forms, not the thread's stack, and every form is decided once whatever its
depth.

**Cycles are Tarjan's strongly connected components.** Each frame keeps the order it was entered in
and the lowest order of a form still open that it reaches. A form whose lowest order is below its
own belongs to a component still open. It passes what it found (admitted, reports) to the form that
invoked it, and waits. The form that entered the component answers for all of it when its own forms
are all asked. This is ADR 4167's construction (the provisional list, `Known::within`) stated as
the standard algorithm. The answers are ADR 4167's: a cycle among forms that mark nothing has no
bottom, `below = MAX_FORM_DEPTH`, and a cycle asked whether it leaves only marks is no.

A frame already answered no asks none of its remaining forms. Those forms are decided when some
other `Do` asks for them.

## What is left

- ADR 4167's first item stands: the chain part of a `Bound` key can differ on exponentially many
  paths.
- `reached_on_chain`'s reachable set is held per form read at the bound. Such a form is invoked at
  a nesting below 64, but a chain of N distinct forms gives up to 64 sets of up to N entries. That
  is memory linear in the forms for each depth, and no fixture or fuzz input is near it.

## Cost

A form is scanned once per question per page, as before. A scan no longer stops at its first `Do`
of a form that answers no, so it may read the rest of that stream once. In exchange, a document
whose forms run past the bound is no longer exponential.
