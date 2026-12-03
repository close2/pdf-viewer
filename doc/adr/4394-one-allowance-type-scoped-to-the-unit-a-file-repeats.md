# 4394 — One allowance type, scoped to the unit a file repeats

Session 2515. Status: **accepted**. Context: review 2498's construction C6 and entry R06,
`CLAUDE.md` principles 3 and 4.

**The decision.** `pdf_syntax::Allowance` is a figure in one unit and the `BoundClass` that names
it. `charge(units, at)` admits a charge up to the figure and refuses the one past it with a `Cut`,
spending nothing, so a byte allowance still admits a smaller read after refusing a larger one.
The type is shared; **each instance is made by the crate that owns the unit an attacker repeats**,
one per unit: one imported FDF file, one function tree, one walk.

**Why not one allowance per document.** Review 2498 argued it and this round keeps the argument: a
document-wide total refuses a large valid document over its life, a parameter on every reader
couples crates that each have one responsibility, and a counter shared across rayon's threads is
contention on the turn path.

**Its first instances**, each keeping its figure:

- `pdf-model`'s `/EmbeddedFDFs` budget: two allowances per outermost FDF file,
  `model/fdf-embedded-files` (64 files, now charged when a file is reached, not only when it
  opens) and `model/fdf-embedded-bytes` (16 MiB decoded). Each cut is recorded and named on `owed`
  as before.
- `pdf-colour`'s function-tree budget: `colour/function-tree-functions`, 4096 functions per root.
  The tree is refused whole as before, and the cut is recorded.
- Every `Walk`'s node allowance (ADR 4395).

**Costs.** A subtraction a charge.
