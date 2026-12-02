Status: complete
Given: 2026-12-02, in conversation — transcribed by the round
Owes: enable row-band cutting alongside restart-interval cutting in the decoder worker, run the prepared A/B (`ab-turn.sh`), and if `issue12841_reduced.pdf` and `22060_A1_01_Plans.pdf` stay inside their bands switch `pdf-model` to `pdf_sandbox::decode` and move `zune-jpeg` to the confined group in `doc/stack.md` and `unsafe_dependencies.rs`; if `22060_A1_01_Plans.pdf` still misses, proceed to a small decoder-worker pool (`Q1609` construction 3)

> Q1614 agree.

Reading: The recommendation is accepted, including the additional `sched_getaffinity` syscall required by `pthread_getattr_np` in `Profile::Decoder`. Enable row-band cutting in the decoder worker (since the worker owns its pool for one frame at a time), run the A/B measurement, switch `pdf-model` to `pdf_sandbox::decode` and move `zune-jpeg` to the confined group if both named rows fit inside their bands, and fall back to a small pool of decoder workers only if `22060_A1_01_Plans.pdf` still does not fit.
