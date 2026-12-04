# 2524 — The window's own reads stop under one allowance, and R12's fifteen are closed

2026-12-04, worktree `pdf-viewer-lane5`, on main at `8ee5cae4a`: the owner's A1743 and A1744 on
review 2498's R12.

**The allowance** (ADR 4455): `pdf_model::displayed_text`, one `Allowance` of
`model/displayed-text-bytes` = 2^24 stored bytes per read of text a person is shown — one field's
`/Opt` or `/V`, one outline, one `/Threads` list — charged before decoding; the cut goes on A1746's
channel, `pdf_archive::repairs::CUTS` maps it, and `repair_classes.rs` holds the mapping.

**The sites** (ADR 4457 has the table), each test in `pdf-model` `tests/hostile_host_reads.rs` or
`viewer-core` `tests/hostile_host_reads.rs`, on the C8 harness, failing on main and passing after:
B05 the allowance, list box rows capped past `MAX_CODES` (main: allocation refused at 64 MiB);
B06 options indexed by label (main: killed at the deadline); B11 popups by set and index (main 9 s,
after 1 s); D09 one walk per document indexed by page, sets in the tab order (main 10 s past 2 s);
B09 field tables in `Document::derived`, a widget-to-field index for focus and pointer (main 10.8
s past 3 s); D03 `Pages::new`'s read in `Document::derived` (main 25 s past 3 s); D02 a reference
already reached is passed over unresolved, and viewer-core's accessibility walk tests `reached`
(main: refused at 64 MiB); D06 outline and thread titles under the allowance, a thread read once
(main: refused); D08's time, role-map ends memoised per type, the root map resolved once (main:
killed); D11's time, `Outline::sections` kept in `Open` and filled by the preparation (main: ten
turns 34 s against a 39 ms preparation, with structure destinations).

**The fifteen.** Q05, Q06, B02, D01: round 2515. Y06: round 2494. The other ten here; D08's and
D11's copies of an indirect map are R04's, round 2518's.

**Found.** D11's turn on main cost little with named destinations: the outline read resolves the
name, so the copy lands at open, not per turn; the turn's cost is in structure destinations. A
dictionary past the parser's `max_dict_len` (2^16 entries) is not read; the role-map test met it.

**Gates.** fmt check exit 0 and clippy `-D warnings --all-targets` exit 0 over `-p pdf-model -p
pdf-archive -p viewer-core`; the worker build exit 0; nextest `--lib --bins --tests` of the three
under `xvfb-run -a`: 4458 run, two failed — a structure cycle's test, whose back-reference is now
passed over (two items, ADR 4461), and the tab-order test past 2 s under load (now 6 s; main 10
s) — both passing on rerun; the manifest lists none.
`cargo check --workspace --all-targets` exit 0; rustdoc `-D warnings --document-private-items` exit
0; `cargo test -p conformance` named three defects, all fixed. Launch exit 101: four instruction
counts below their bands (xfa_filled_imm1344e open 270.5 k, frame 3282.7 k; opt_demo 394.8 k,
3111.6 k; main's train of 2026-12-02 read 284.7, 3319.7, 404.1, 3180.5). Turn exit 101: 18 judged,
6 outside, the rows not printed by the section; the raw rerun and both A/Bs against main are owed.
