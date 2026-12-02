# 2458 — The confined turn back and open, cut toward their bands

2026-12-02, worktree `pdf-viewer-lane5`. ADR 4256's two cuts and its open question about
`bug1815476.pdf`, each with a failing test first and the A/B re-run. ADRs 4269 to 4272.

- **The turn back (ADR 4269).** `HeldLists` forgot the page a turn left, so the worker's unchanged
  bytes for it decoded into new `Arc`s and the device uploaded it whole again. It now holds the
  pages the last frame to leave any left, one spread as the worker keeps one, inside
  `Command::MemoBudget`. Failing first: `a_turn_back_onto_the_page_just_left_finds_the_same_arc`
  and, against the real worker, `..._hands_back_the_list_drawn_before`. Boundary +18.80 → +0.27
  ms on BPC, +15.95 → +2.52 on EC3.
- **The worker's start (ADR 4270).** `quorra-confined` already starts it from `main` beside its
  instance thread; the instrument did not. It now does, and prints `worker_start_ms` (5.8 to
  12.3) and `worker_wait_ms` (0.002 to 0.005): the start is wholly inside the bring-up.
- **bug1815476's 40 ms (ADR 4271)** was page one's interpretation inside the open's answer
  (ADR 1539), which the in-process open never carries. Now `FRAME_ANTICIPATE`, an exchange of its
  own that a host asks for after the open (`Confined::anticipate`), greeting `PDFVCF20`. Failing
  first: `an_open_before_the_viewport_answers_before_page_one_is_interpreted`. Boundary +40.31 →
  +0.34 ms.
- **The trap.** The first construction interpreted page one unasked after the open's answer:
  every crate test passed, and the A/B's worker died on every run of `bug1815476.pdf`, whose CCITT
  decode asks the host on the pipe outside an exchange. `a_page_one_that_asks_its_host_is_
  anticipated_inside_an_exchange` fails with it planted back.
- **The sitting** queued 72 minutes behind another round's launch gate and ran at a load of 27 to
  36. Turn back in band on all three rows; the open's boundary +0.9 ms or less but on 2008 (+4.2);
  `turn_ms`'s boundary +1.3 to +4.4 is untouched, and EC3's is out of band (ADR 4272).

Ledger: no row moves; nothing a page draws changes.

**Gates.** Over `-p viewer-confined -p viewer-ui`: fmt 0; clippy `-D warnings --all-targets` 0;
workers' `--bins` 0; nextest `--lib --bins --tests` 301 of 301 (0 failed, 0 expected); rustdoc 0;
fuzz `cargo check --bins` 0; `cargo test -p conformance` 0 (after one fix: ADR 4272 had named
a log outside the tree). The counted launch 0: 37 figures banded, 0 outside; the turn walk 0: 36
banded, 27 judged, 0 outside, at a load of 28.

Left, in order: profile the forward turn's boundary (codec, crossing, glyph uploads) and cut it —
interning across frames is the candidate; a quiet sitting for the open on BPC and `opt_demo.pdf`;
then the default switch (A1128 option 2).
