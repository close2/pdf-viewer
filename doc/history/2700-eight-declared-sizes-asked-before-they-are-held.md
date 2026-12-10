# 2700 — Eight declared sizes asked before they are held

2026-12-10, `pdf-viewer-lane6` on branch `round-2700` (66a04855f, `main`). The audit lane: Q012's
fourteen open members (review 2498's R01, R03, R05, R06), lowest crate first. Eight closed, every
test failing first on a plant held small for a shared machine.

- **2490-N07** (ADR 5805). A `/Filter` of more than 64 stages is the cut
  `syntax/filter-chain-stages`, asked of the array's length in `stated_chain`/`filter_chain`
  before an element is resolved; `Pumping::of` and the cross-reference route hold it too.
- **2490-N08**, **N10** (ADR 5806). The unpruned closure walks the table's numbers, not `1..Size`
  (a million nulls cached before); a stream section gives back its free records' room; copies of
  earlier revisions' tables share one allowance, `syntax/revision-table-entries`.
- **2490-N13** (ADR 5807). Page membership is a set in `push_down` and `thread_beads`; the per-page
  closures are argued from Table F.4 item 4, which lists every shared object a page references.
- **2491-Q10** (ADR 5808). An `Indexed` table is decoded to m x (hival + 1) bytes, hival at most 255.
- **2495-L07** (ADR 5809). ICC tables are checked against their tag before reserving (16 MiB before).
- **2495-L05** (ADR 5810). A Type 4 program is bounded at each instruction, over borrowed tokens.
- **2495-L06** (ADR 5811). §10.8.3's simulation combines at most 32 colourants, each `/Colorants`
  entry parsed once and unsimulated; a special-family alternate reverts the space (§8.6.6.4).

Two new bound classes join `pdf-archive`'s `CUTS`. No ledger row changed; no owner audit file was
edited. `pdf-colour/tests/stated_sizes.rs` uses the test-support counting allocator.

**Gates.** `final.sh` over `-p pdf-syntax -p pdf-colour -p pdf-model -p pdf-archive`, first run: fmt 0,
clippy 0, bins 0, nextest 0 (4671 passed, 30 skipped; audit-diff failed 0, expected 0), rustdoc 0,
conformance 100, fuzz 0 (`MAX_FILTER_STAGES` is a new public constant), release worker 0, corpus 0.
Conformance's two failures were this round's: this paragraph's shape, and the census line moved
away from its class in `decode_direct` (now marked); the second run's statuses are the report's.

**Trap.** A bound asked after the work is a report, not a bound: L05's count, L07's reservations and
Q10's lookup each had the right figure and asked it once the cost was paid.

**Left, in order.** (1) 2493-Y04: an image's chain with no codec read by `decoded_prefix` to what
its grid uses (pdf-syntax `image_stream_reported` plus pdf-model's dispatch and decode-ahead).
(2) pdf-font's 2492-U09, U10. (3) pdf-model's 2497-D10, 2493-Y05, 2491-Q11. (4) The 17 members
counted fixed on a record alone, confirmed against the code. (5) 2495-L08. (6) D05's
`pdf-transform` callers once lane 4's round 2697 has merged.
