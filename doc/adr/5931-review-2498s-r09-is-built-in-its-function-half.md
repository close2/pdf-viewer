# 5931 — Review 2498's R09 is built in its function half, and its image half stays argued

Session 2715. Status: **accepted**. Context: review 2498's R09 and its construction C9; review 2495
findings L01 and L04; review 2493 finding Y02; ADRs 1809, 5656, 5685, 5688; A1743.

## Context

The queue carried R09 as "C9 one evaluation price not built: Y02 L01 L04 open". On this tree that line
is stale: round 2685 built the price and both function findings, and round 2681 the images' half.

## Reading

- **The price** is `Function::evaluation_cost` (corners, instructions with `copy` and `roll` weighted,
  the costliest stitched member) and `ColourSpace::evaluation_cost` (its tint transforms), ADR 5688.
- **L01** (ADR 5685): a type 0 function walks only the corners of inputs with a `/Size` of two or
  more, and more than `MAX_INTERPOLATED_INPUTS` of those is refused by name.
- **L04** (ADR 5688): a function-based shading's request is held to `MAX_SHADING_STEPS` cells × cell
  cost, coarsened by §10.7.3's "internal limits", never refused.
- **Y02** (ADR 5656): a tuple of sixteen bits or fewer is converted at most once through an exact
  table. A wider tuple stays on the hashed memo, bounded by its pixels and not refused: R09's own
  text says these are "not refusals to add" inside the confined worker, where ADR 1809 makes time
  the person's to stop, and a host with no stop is A1743's allowance, owed with R12's sites.

So the evaluations draw on one price where a cheaper construction exists that changes nothing the
standard fixes (a coarser lattice is §10.7.3's), and an image, whose samples the standard fixes, has
none: a refusal by name there would be the refusal R09 and ADR 1809 decline. The brief's "refused by
name past it" is therefore not built for images; that is this round's reading, not a new decision.
