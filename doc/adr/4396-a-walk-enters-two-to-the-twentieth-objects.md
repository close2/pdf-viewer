# 4396 — A walk enters at most 2^20 objects, in the host as in the worker

Session 2515. Status: **accepted**. Context: the owner's `doc/questions/A1743`, ADR 1809,
review 2498's entry R12, ADR 4395.

**The decision.** `pdf_syntax::walk::WALK_ENTRIES` is 2^20, and it is every ported walk's node
allowance unless its reader argues another. Each walk keeps the depth constant its reader already
had (`MAX_FIELD_DEPTH` 64, `MAX_ORDER_DEPTH` 16, `MAX_EXPRESSION_DEPTH` 32, `MAX_INDIRECTION` 8),
now as the walk's stack guard.

**Why this figure.** It is the owner's: A1743 asks for "a generous work allowance (e.g. 2^20
objects entered …)" on host-side reads. It is far above any document's walk — the largest field
tree, structure tree or `/Order` a person can use runs to tens of thousands — and far below a
hang: a million entries, each a lookup in the object cache, is under a second. It is not tuned to
a corpus. In `Mode::Once` a walk cannot pass the number of objects the file holds, so the figure
binds only `Mode::Paths` and a file of more than a million objects in one tree.

**Why the host too.** ADR 1809 retired the operator count because time is the person's to stop,
by killing the confined worker. A read in the window's own process — an open, an import, the
layer panel — has no such stop, so a bound there is not the count 1809 retired: it is the only
bound there is. A1743 agreed, and kept ADR 1809 for the worker and 2307-S01 (moving host reads
into a worker) as the longer direction. Q05, Q06, D01 and B02 are host-side and ported under it.
