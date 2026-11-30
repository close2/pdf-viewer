# 2416 — XFA's read is priced in the launch gate's units

A measure round on main at `c67a9733a`, in the worktree `pdf-viewer-lane5`. It took review 2391's
group G5 findings Y09 and Y20. Both say ADR 3918's "page one affords XFA's merge" stood on warm
time, on whole-RSS memory, and on a bring-up allowance `CLAUDE.md` does not state. ADR 4099 records
the measurement and supersedes ADR 3918's two launch claims. 3918 gained a pointer line only.

- **Instrument.** The launch gate's own children, run by hand with a probe thread that is not
  committed to the harness; its patch and driver are ADR 4099's appendix. The thread reads, opens and
  calls `xfa::merged` beside the document thread, and its start and end go on ADR 1544's timeline.
  Children with and without it were interleaved, two sittings of nine, loads 14 to 27.
- **Y09.** `peak_anon_mib` with the read: `xfa_dhl_shipment` 28.75 to 30.40 MiB against 1.96 to
  3.05 without it, so the read adds 26 to 27 MiB. The other three forms add 12 to 20 MiB, and the
  control adds 0.01 to 0.06. By the file's rule a `/NeedsRendering` row carries 25.5 .. 33.5 (dhl)
  and 16.0 .. 26.0 (`xfa_filled_imm1344e`). No row was added: imm1344e is already a row, and the
  wiring round restates its band. dhl and the other two are linked Bugzilla attachments with no
  licence stated.
- **Y20.** Cold reads of the shipment form took 68.9 ms at the fastest, above `bring_up_ms`'s
  ceiling of 65.3, and in 16 children of 18 the read ended after the device was up. On imm1344e
  that was 3 of 18. The disk's share is 2.6 to 6.0 ms cold against 0.9 to 2.5 warm; the rest is
  decoding and parsing.
- `xfa_merge_cost` now prints the file's read time and the anonymous high-water above what was
  allocated before the read, in the gate's unit. Its "section 5" and `xfa::merged`'s became
  section 6. `doc/todo/78` section 6 carries both tables and the new verdict.

No public type changed. `pdf-model` changed in one doc comment and an example, so no launch run
was owed.

Ledger: no row moved. The round measured a plan and touched no clause.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-model -p conformance`;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the two, 3737 passed and 2 failed, both
this record's own evidence and gates rules, fixed and passing in `cargo test -p conformance` 0; no
failure in `expected-failures-current.json` (none). Rustdoc `--document-private-items` of
`pdf-model` 0. No reverse dependent was run: nothing they compile against changed.
