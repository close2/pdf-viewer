# 2701 — The settled rows read again from §7.3, and a keyword inside an array reported once

2026-12-10, `pdf-viewer-lane7` on branch `round-2701` (66a04855f, `main`).

**The order.** `reading_order -- 7 8 9 11` from §7.3 (rank 58 on this base, the brief's rank 88 before the earlier
rows moved) to §11.7.4.5 (rank 91): commits f56417405, 2ab2df03c, 414fc3669, 9761c62d4, 0e8c65582, c1ea1d2f1,
653f216d6, 672288c9e, 7aec28452, f79d0dd6e and e99afe367, 34 rows. Each clause read in the PDF, every quotation
checked mechanically against the flattened PDF text and `doc/md/`, named items and claims against the tree.

- **§7.3.6**: "Annex C's implementation limit" — Table C.1 names no number; the bound is this tree's.
- **§8.4**: Table 52's transfer function left out; smoothness called "the one silence" though §10.7.3 is `implemented`.
- **§8.6.6**: "§8.6.6.5 is `departed`" — it is `implemented`; the ceiling for an `implemented` row is
  `FILE_ONLY_EVIDENCE_CEILING`, not the `partial` one.
- **§8.6.5.6**: "four indirect cases" — the clause lists three. **§7.4.4.2**: NOTE 2's 1365:1 is §7.4.4.1's.
- **§8.9.5.3**: §10.7.4 "forbids averaging" now quoted. **§8.6.5.7**: a test listed twice.
- **§11.5**: "both backends" — `render-cpu`, `render-gpu` and `render-raster` all reach `SoftMask::value`.
- **§11.6.5.2**: "The four tests named" — eleven are named; the three that hold the routes and `/Matte` named.
- **Quotations**: §8.6.4.1 "[o]therwise", §8.6.5.1 "[s]etting", §8.6.5.6 "[i]f", §11.6.2 "[a]t", §11.4.6 an
  ellipsis; §7.4.7 quoted §7.4.10's row in words that row does not use.
- **Corpus counts, crawl figures, timings and other renderers' values gone**: §7.7.4, §7.10, §7.10.2, §8.6.5.3,
  §8.6.5.4, §8.6.5.6, §8.6.5.9, §8.6.6, §8.6.6.4, §8.9.5.3, §9.3.8, §11.3.4, §11.6.2, §11.6.5.2; history
  sentences out of §8.6.5.1, §7.4.4.2 and §11.7.4.3.
- Read and true: §7.3, §7.4.4, §7.6.4, §7.6.7, §8.6.5, §8.7, §9.6.2, §9.7.3, §9.7.4, §8.10.4.2, §11.7.4.5.
- **§7.3.6**: new `stream_faults_by_name.rs` test, a `Tc` inside a `TJ` array reported once as the stream's fault
  and nothing else; with `steps.rs` dispatching a keyword at any array depth it failed (`OperandOutsideItsArray`).

**§11.6.4.2's `/Background`.** §8.7.4.3 Table 77 applies it "only when the shading is used as part of a shading
pattern, not when painted directly with the sh operator", and §8.7.4.2 says it "is ignored": the `sh` arm
dropping it is the clause, not a defect, and the row quotes both. No status moved.

**Gates.** `final.sh` over `pdf-model`, with `platform-check --lint x86_64-pc-windows-gnu` added (as 2698's):
fmt 0, clippy 0, bins 0, nextest 0 (3450 run, 3450 passed; `audit-diff.py`: failed 0, expected 0), doc 0, windows 0.
No fuzz check. Conformance 100: this paragraph, and `hostile_shapes.rs`'s `a_body_past_its_processor_time_is_named`
(a 400 ms spin read as under 50 ms of processor time under four lanes' load), which passed on the re-run; that
re-run failed only this record's length, which is 39 lines after it.

**Left, in order.** (1) `reading_order -- 7 8 9 11` from §7.4.7 (rank 92 on this base, 16a4f2657); its quotation
misses (§7.4.7, §11.4.6) are fixed, the claims are not read. (2) §11.7.4.3 and §8.6.5.7 were read for quotations,
history and named tests more than formula by formula.
