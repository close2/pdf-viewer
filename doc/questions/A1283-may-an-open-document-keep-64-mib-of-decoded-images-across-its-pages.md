Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: none — built in session 2434: `FontCache::set_memo_budget`, `Command::MemoBudget`, the `--document-memo <MiB>` word every window reads, `QUORRA_READER_DOCUMENT_MEMO` and `quorra_document_memo` (ADR 4171)

> Q1283: your recommendation

Reading:
Option 3. Expose the per-document decoded-image and colour-profile memo budget (`pdf_model::content::MEMO_BUDGET`) as a host-configurable setting defaulting to 64 MiB (matching `RASTER_BUDGET`, delivering the 150–270 ms → 11–17 ms shared-resource page-turn win by default while letting low-memory or multi-document hosts dial the cache down or off).
