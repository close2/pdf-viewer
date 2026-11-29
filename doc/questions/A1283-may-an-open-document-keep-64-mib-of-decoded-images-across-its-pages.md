Status: complete
Given: 2026-11-29, in conversation — transcribed by the round
Owes: keep the per-document decoded image and profile memo budget at 64 MiB by default and expose it as a host setting so low-memory hosts can lower or disable it (option 3)

> Q1283: your recommendation

Reading:
Option 3. Expose the per-document decoded-image and colour-profile memo budget (`pdf_model::content::MEMO_BUDGET`) as a host-configurable setting defaulting to 64 MiB (matching `RASTER_BUDGET`, delivering the 150–270 ms → 11–17 ms shared-resource page-turn win by default while letting low-memory or multi-document hosts dial the cache down or off).
