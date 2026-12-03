# 4395 — One reference walk

Session 2515. Status: **accepted**. Context: review 2498's construction C2 and entries R01, R12
and R15; ADR 1496; ISO 32000-2 §7.3.10; `CLAUDE.md` principles 3 and 4.

**The decision.** `pdf_syntax::walk::Walk` is the reader's one walk over references:

- `Mode::Once` enters an object once (`Visit::Seen` after), for a reader that collects a set;
  `Mode::Paths` enters it once per path and charges each entry, ADR 1496's page-tree reading.
  In both an object on the current path is `Visit::Cycle`.
- `enter(object, body)` checks, in order: the walk already cut, the cycle, the seen set; then
  charges the `Depth` (kept as a stack guard) and the node `Allowance` **before** `body` resolves
  anything; a direct object (`None`) is charged too. After a cut every visit is `Visit::Cut`, so a
  reader unwinds without asking again.
- `remembered(object, memo, body)` answers an object evaluated on an earlier path from the memo
  without entering or charging it: an evaluation over a DAG is linear.
- `end(document)` records the cut, if any, on the document's channel and hands it back.

**Why a closure.** `enter` runs the body between its push and its pop, so no reader can forget to
leave, and the recursion a reader already has keeps its shape: it threads `&mut Walk` where it
threaded `depth`.

**Ported** (each site's test in `pdf-model`'s `hostile_walks.rs` or `hostile_forms.rs`, on C8's
`wide_dag` and `chain`, failing on main and passing after): Q05 `/Order` (Once), Q06 the layer
panel's `/VE` gathering (Once), Q07 `/VE` evaluation (Paths with a memo), D01 a structure
destination's page (Once), B02 an FDF `/Fields` tree (Once), and in `pdf-font`'s
`hostile_cmaps.rs` U14, the `/Encoding` and `/ToUnicode` `/UseCMap` chains (Once, a cycle now a
refusal or the repair class `font/to-unicode-use-cmap-cycle`, the depth a cut). The private depth
counters of those six readers are gone. A `/VE` naming itself is now `Visibility::Malformed`, named as what it is,
where it was reported as too deep.

**Costs.** One set insert an object entered. Page one's walks are unchanged; Q05's `/Order` read at
open falls from unbounded to linear.
