Status: complete
Given: 2026-12-04, in conversation — transcribed by the round
Owes: accept and merge C1 (round 2518), retaking the `Well-Tagged-PDF-WTPDF-1.0.pdf` open band once (recording the glibc per-thread arena breakdown in its ADR) and retaking the eleven improved bands downward; then follow up with Option 2 (switch the open-memory instrument to live-heap peak from the counting allocator, keeping resident high-water as a separate coarser figure, and retake bands once on the new instrument)

> Q1865 agreed

Reading: Option 1 now to unblock and merge C1 immediately (retaking the single WTPDF band and the eleven improved downward bands with the glibc arena-retention breakdown documented), followed by Option 2 to switch the open-memory metric to live-heap peak from the counting allocator so allocator arena noise does not false-fail genuine memory reductions in the future.
