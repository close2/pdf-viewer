Status: complete
Given: 2026-12-02, in conversation — transcribed by the round
Owes: build constructions 1 (threads in the decoder worker: `clone` with `CLONE_THREAD` alone, `rseq`, `set_robust_list` per ADR 4060, parent-supplied `rayon` thread count) and 2 (shared-memory `memfd` raster transfer per ADR 3514) together, re-measure `issue12841_reduced.pdf` and `22060_A1_01_Plans.pdf`, and if both stay inside their bands switch `pdf-model` from `decode_in_place` to `pdf_sandbox::decode` and move `zune-jpeg` to the confined group in `doc/stack.md` and `unsafe_dependencies.rs`

> agreed on all

Reading: The recommendation is accepted: build constructions 1 (threads in the decoder worker, matching ADR 4060's interpreter profile with parent-passed thread count) and 2 (shared-memory `memfd` raster transfer, matching ADR 3514's descriptor-passing pattern) together, then re-measure the turn. Both mechanisms already have precedent in the tree, avoid multi-process memory overhead, and `memfd` also benefits other large rasters crossing the sandbox boundary. If `issue12841_reduced.pdf` and `22060_A1_01_Plans.pdf` return inside their bands, switch `pdf-model` to `pdf_sandbox::decode` and move `zune-jpeg` into the confined group.
