# 2691 — The settled rows read again from §7.6.4.1, and §9.7.5.4 e)'s unrecognised keyword

2026-12-10, `pdf-viewer-lane7` on branch `round-2691` (72d3af44e, `main`).

**The order.** `reading_order -- 7 8 9 11` from §7.6.4.1 (rank 35 on this base): ranks 35 to 64, each clause read
in the PDF and its note checked against the code. The rows before it keep their places.

- **Read and true**: §7.9.2.4, §7.12.3; §8.5.3.3.2 and §8.5.3.3.3 but for their code lists.
- **§7.6.4.1**: `LOCKED` is empty, not "eight corpus documents"; the census paragraph gone, `LOCKED` named.
  `viewer_host::restrictions` is `restriction`; bit 12's fixture is `printing.rs`'s test, now named.
- **§7.6.4.3.3**: step (f) says the block and /P "shall match", not that the block wins (ADR 2962).
- **§7.6.4.4.2, §7.6.4.4**: "`CLAUDE.md`'s closed exclusion list puts out of scope" a writer's /O — no exclusion
  says so; the writer stores `/V 5 /R 6` alone. Corpus counts gone.
- **§7.7**: "the three subclauses" — §7.7.1 to §7.7.4 are four, §7.7.3.3 a grandchild. **§7.9**: seven
  subclauses, six structures. **§7.9.2**: a quotation of another row's note, not the standard.
- **§7.9.6, §7.10.4, §8.4.3.4**: quotations not verbatim (a shortened sentence, `𝑚 = 1 )`, emphasis inside one).
- **§7.11**: "nothing in `crates/` names `/Ref`" — `pdf-archive`'s PDF/A check does.
- **§8.4.4**: "an ICC transform this tree does not yet choose between" — `ri` selects the A2B table (`icc::A2b`).
- **§7.6.4.3.3, §7.7.3.4, §7.10.4, §7.10.5, §7.10.5.1, §7.11.4, §7.11.4.2, §8.3.4, §8.4.2, §8.4.3.3, §8.5.2.1,
  §8.5.3.1, §8.5.4**: corpus counts, crawl figures, timings and history gone; whole-file test entries named.
- **Code lists** named where items live in §7.6.4.1, §7.6.4.4, §7.6.4.4.2, §7.7, §7.7.3.4, §7.9.2, §7.9.6,
  §7.10.5, §7.11, §7.11.4.1, §7.11.4.2, §8.3.4, §8.4.4, §8.5, §8.5.2.1, §8.5.3.1, §8.5.3.3.2, §8.5.3.3.3.
- **§9.7.5.4 e)**: new `cmap.rs` test, an unrecognised keyword ends the section it stands in; with the parser's
  `_ => section = None` arm made `_ => {}`, an operand after `beginusematrix` was read as a range and it failed.

No status moved.

**Gates.** `final.sh` over `pdf-font` (no `pdf-syntax` change, so no Windows lint): fmt 0, clippy 0, bins 0,
nextest 0 (533 run, 533 passed; `audit-diff.py`: failed 0, expected 0), doc 0. No fuzz check (no public type
changed). Conformance failed this paragraph alone, and is 0 after it.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from rank 65 (§8.6.4, 6b589f55a). (2) §8.6.5.8's row may
carry §8.4.4's "does not yet choose between" intents; read it against `icc::A2b`. (3) `function.rs`'s missing
`/N` (Table 40), lane 6's.
