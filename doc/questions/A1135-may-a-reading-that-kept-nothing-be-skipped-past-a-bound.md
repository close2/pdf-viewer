Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: replace ADR 3929's arbitrary 2^20 empty-reading operator cutoff with exact, limit-free Form XObject DAG defenses — memoizing provably markless/side-effect-free Form XObjects bottom-up across the form DAG (using §8.10.1's save/restore guarantee) and exact /BBox-vs-clip culling — leaving any remaining adversarial time-only case to user cancellation per ADR 1809

> Q1135 (amended 2026-11-29): I don't like the idea of imposing arbitrary limits ... please do so (replace the 2^20 heuristic with exact markless-form DAG memoization + /BBox-vs-clip culling and drop the arbitrary numeric cutoff)

Reading:
Amended on 2026-11-29: do not keep an arbitrary `2^20` numeric operator bound. Instead, defend against exponential Form XObject DAG bombs (`2307-S04`) using exact, zero-false-positive techniques:
1. **Exact markless-form DAG memoization:** Because ISO 32000-2 §8.10.1 guarantees that invoking a Form XObject via `Do` saves and restores the graphics state, a Form XObject whose stream (and every nested Form XObject it reaches) contains no painting operators and produces no readback/marking side effects can never alter the output in *any* graphics state or clip. Memoizing this property per `ObjRef` collapses a 40-level `2^40` empty-form DAG in `O(|V| + |E|)` (microseconds) with zero arbitrary cutoff and no clip-dependent loss.
2. **Exact `/BBox`-vs-clip culling:** Since §8.10.1 clips every Form XObject to its `/BBox`, skip entering a Form XObject whenever its transformed `/BBox` is disjoint from the current clip's bounding box (handling the variant that hides real painting operators behind a disjoint clip).
3. **No arbitrary operator cap:** Remove ADR 3929's `2^20` heuristic cutoff and leave any remaining adversarial time-only case (e.g. painting operators inside `/BBox` that all carefully miss the clip geometry) to user cancellation / interruption per ADR 1809.
