Status: complete
Given: 2026-12-03, in conversation — transcribed by the round
Owes: measure the worker crossing cost apart from the decode on `issue12841_reduced.pdf`, eliminate the measured crossing overhead (candidates: reusable pre-faulted `memfd` across requests and zero-copy handoff of the mapped region to the image), then build a small decoder-worker pool (`Q1609` construction 3) only if `22060_A1_01_Plans.pdf` still misses its band, and re-run the A/B before switching `pdf-model` off `decode_in_place`

> Q1727: agreed

Reading: The recommendation is accepted. Profile the crossing cost separately from the decode on `issue12841_reduced.pdf`, remove the measured crossing overhead first (reusable pre-faulted `memfd` and zero-copy mapped-region handoff), and only add a small worker pool if `22060_A1_01_Plans.pdf` still misses its band. Keep the in-place route until both rows fit inside their bands.
