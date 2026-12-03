# Q1744 — Is a node allowance on the field tree's downward walk a limit on the range of inheritance?

Source: review 2498, entries `2498-R01` and `2498-R04` (findings `2496-B01`, `B07`, `B08`, `B09`);
ISO 32000-2 §12.7.4.1 and §12.7.4.2; ADR 2448.
Status: **open**. It is answered when
`A1744-is-a-node-allowance-on-the-field-trees-downward-walk-a-limit-on-inheritance.md` exists
beside this file.

## Why it needs the owner

§12.7.4.1 says:

> An interactive PDF processor shall not limit the range of inheritance for field dictionaries.

ADR 2448 built that reading. There is no link bound, each field is resolved once, and a cycle is
found without a set. Review 2498 proposes one reference walk (C2), which charges a node allowance
on entry, for every walk over the document's objects, including the field tree's two downward walks
(`view::field_tree`). B01's fully qualified names grow with the square of the depth, and a cap on
their bytes is a second bound on the same tree. Neither touches the upward `/Parent` chain that
inheritance reads. But a field the downward walk does not reach has no qualified name and no row in
the table, so a reader could call that a limit by another route. ADR 2448 is a ratified reading, so
the line is the owner's to draw.

## Options

1. **The allowance on the downward walk only, and names kept as parent links.** The upward chain
   stays unbounded, as ADR 2448 has it. A qualified name is built on demand from a field's links,
   so it costs nothing per level, and B01 is closed without a byte cap. The downward walk stops
   only past an allowance far above any form (for example 2^20 fields), with a typed cut.
2. **No allowance anywhere on the field tree.** B01 is closed by parent links, and B07 and B08 by
   shared values (C1). The walk's cost stays bounded by the file's objects through its visited set,
   which it already keeps.
3. **Option 1 plus a byte cap on stored names**, reported as a cut.

## Recommendation

Option 2. It is the reading ADR 2448 already implies. The visited set the downward walks keep
bounds them by the file's own objects, and parent links and C1 remove the two amplifications without
a new number. Option 1 is the fallback if the owner reads R12's host-side argument (Q1743) as
covering the field table too.

Meanwhile the tree keeps today's behaviour, and B01, B07, B08 and B09 stay open.
