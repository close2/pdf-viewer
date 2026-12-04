# 4459 — The page tree is read once per document

Session 2524. Status: **accepted**. Context: review 2497's D03, review 2498's R07, ADR 2448,
`CLAUDE.md` principle 2 (incremental parsing).

**The decision.** What `Pages::new` reads — the catalogue's root, the count (believed or counted),
the descent that checks a believed count reaches a page, the §14.11.2 boundaries and the recovery
scan — is kept in `Document::derived` behind a `OnceLock`, the scan as an `Arc<[Recovered]>`. A
second `Pages::new` is a lookup and a copy of the root dictionary; the per-instance search
counter (ADR 3420) stays per instance.

**Why.** A file decides whether the read is a lookup or a scan of every object, and `viewer-core`
made a `Pages` for every page arriving on screen, every thumbnail and every read-ahead: a tree
leading nowhere paid a whole-file scan each time. Page one still reads only what it did, once.

**Costs.** The repairs the read records are recorded once rather than per call.
