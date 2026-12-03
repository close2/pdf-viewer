# 4389 — The stacking control yields to the pool before each document, so it stacks every run

Session 2514. Status: **accepted**. Context: review 2488 finding X03; ADRs 3941, 4239 and 4251;
trap 13.

`a_par_iter_walk_stacks_documents_on_a_waiting_thread` asserted that some thread held two
documents at once. That happens only if rayon steals a queued document onto a thread that is
waiting inside a decode, and rayon permits that without promising it. The twin
(`an_own_threads_walk_holds_one_document_per_thread`) means something only because this control
has shown the hazard.

**Decision.** Each document's work calls `rayon::yield_now` once, inside the per-thread count and
before its decode. Off the pool (`own_threads::map`) it does nothing. On the pool, the first yield
of the walk always finds a queued document. When it runs, no document has finished. Each thread
pushed the right halves of its splits before it reached its first document, and a thread steals
again only after it has finished what it stole. So a half holding a document waits in some deque,
and the yield runs it on top of the yielding document. The control's `deepest >= 2` is therefore a
judgement made on every run. The twin keeps its meaning, because the same yield is in its work.

**Cost.** The control no longer shows that a decode, by itself, stacks. It shows that the walk
stacks wherever a document yields, which is the hazard `own_threads` exists for.
