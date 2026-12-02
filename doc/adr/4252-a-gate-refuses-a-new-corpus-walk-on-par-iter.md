# 4252 — A gate refuses a new corpus walk on `par_iter`

Session 2454. Status: **accepted**. Context: ADRs 3941 and 4251; traps 13 and 25.

ADR 3941 left the corpus walks that interpret inside a `par_iter` to be converted "when next
touched", and the write-side walk was next touched by overflowing (ADR 4239). A rule kept by
attrition is kept until it bites, so `tools/conformance/tests/parallel_walks.rs` holds it.

**What it reads, derived** (trap 25): every workspace member's `tests/`, `examples/`, `benches/` and
`src/bin/`, the whole `src/` of a member under `tools/`, and `corpus-classes`'s `src/`, the one
library whose work is a walk. It counts `.par_iter(` and its six siblings outside `//` comments,
per file. A library's own parallel iterators over bands or samples are nested work — what a walk's
thread waits on — and are not read.

**What it refuses.** A file with a parallel iterator that `HELD` does not name; a held file with
more than its entry states (a new walk beside a kept one); a held file with fewer, or none (the
entry is lowered or removed, so the list says what the tree holds). Every entry has a reason. A
planted source and a planted tree are named before the tree's answer is read.

**The census examples are held as a class.** The examples under `crates/*/examples/` that walk the
corpus are run by hand and by no gate; each is held with `A_CENSUS`'s reason — not traced, moved
when next touched — and the gate stops a new one. Tracing each is left as work, in the record.

**Rejected.** A list of walk files written by hand to scan: it would miss the next one, which is
the walk the gate exists for. A lint on `par_iter` everywhere: a library's band parallelism is
correct where it is.
