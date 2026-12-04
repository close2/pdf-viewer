# 4450 — A clipped group whose alpha is shape is the oracle's region

Session 2523. Status: **accepted**. ADR 4425 point 2; ADR 4448; ISO 32000-2 §11.6.4.3.

## Context

ADR 4425 point 2 said `alpha_is_shape` "changes nothing outside a knockout group", because shape
and opacity multiply the same way in §11.4's result. The first read-back of `ausgabe1-evince`
(RFC 0017 §2.2) contradicted it on 22 of 46 pages: every page and the reader's list were the same
command for command except four isolated groups each, under alpha soft masks, whose `/AIS` was
true, and the read-back differed from the oracle by up to 62 levels on a few thousand pixels.

The cause is the oracle's and it is deliberate: `render-cpu`'s `group_blit_mask` takes a clipped
group's clip into the group's buffer *as shape* when the group is isolated and its alpha is shape
(ADR 0492), where any other group is blitted through the clip's mask. Both are anti-aliased
readings of the same geometry; they round an edge where a clip crosses a mark differently. ECMA-388
has no alpha source flag, so a consumer composes such a group the second way, and so does the
read-back.

## Decision

1. **A group whose `alpha_is_shape` is true and which has a clip is a fallback region**, named
   "clipped group whose alpha is shape (§11.6.4.3)". An unclipped one is still a canvas: the two
   routes are the same there.
2. ADR 4425 point 2's sentence stands for the composition and not for the oracle's rounding; the
   bound of ADR 4448 is not widened to absorb it.

## Consequences

`ausgabe1-evince` gains a region per such group. Whether the oracle's edge is the one a printer
should get, or the masked blit is, is a question for `render-cpu` and not for the writer, and a
construction that lets the group be vectors returns here with the measurement.
