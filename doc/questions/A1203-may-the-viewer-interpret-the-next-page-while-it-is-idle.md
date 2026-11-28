Status: complete
Given: 2026-11-28, in conversation — transcribed by the round
Owes: build review 2327's G1 per-document caches first, then price and add idle-time cancellable interpretation of page N+1 (starting after page N presents, within the display-list memory cap) while keeping page N-1 cached, measuring forward and backward turns in the launch gate

> all others agreed (Q1203: Option 1, gated on G1 per-document caches first)

Reading:
Option 1, gated on building review 2327's G1 per-document caches first. Once G1's non-speculative caches are in place, price and implement idle-time background interpretation of page `N+1` (started only after page `N` has presented, running on a dedicated thread, cancelled on any incoming command, bounded by the display-list memory cap) while also retaining page `N-1` so backward turns are free, and measure both forward and backward turns in the gate.
