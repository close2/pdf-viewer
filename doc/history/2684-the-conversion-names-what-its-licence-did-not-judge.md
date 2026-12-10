# 2684 — The conversion names what its licence did not judge, and the walks charge every entry

2026-12-10, worktree `pdf-viewer-lane4`, branch `round-2684`, base `38d67dfe1`. The PDF/A converter
lane: 2320-L11's converter half, round 2680's three follow-ups, and 2312-A01.

- **2320-L11, converter half** (ADR 5677). `Achieved::unjudged_writings` names, per unchecked row,
  the output's objects that `pdf_archive::unjudged` lists and the source does not hold byte for
  byte (stored bytes, resolved `/Filter` and `/DecodeParms`, against the source's own `unjudged`):
  the conversion's writings the licensing verdict did not judge. Bytes and not numbers, because the
  settling pass renumbers twice. Printed under the second verdict and carried in the JSON. The
  end-to-end test: a source naming no packet gets one written and named; the carried destination
  profile is not. It fails first (`left: []` against the expected row).
- **`/BM` in a written appearance** (ADR 5681): premise does not hold. Table 166's `/BM` has no
  "shall not be used" clause and EC3 struck `BM` from §12.5.2's ignore list; the conversion keeps
  `/BM` on the annotation, so writing it into the stream would blend twice. Argued, no code.
- **A role-mapped `Document`** (ADR 5678). `tagged::the_one_document` asks `Tree::standard_role`,
  accepting only a mapping that ends in the namespace the element states; a literal `/Document`
  the map sends elsewhere is no longer taken for one.
- **`count_leaves` on W12's shape** (ADR 5679): premise holds, in all seven of `page.rs`'s walks —
  an entry naming no object, no reference or a cycle cost a lookup and no budget. Each walk now
  charges a node before reading it and an entry it skips; `update::leaves_under` charges a
  non-reference entry likewise. The test reaches the bound with 1100 × 1100 dangling entries and
  fails on the old walks (run with `page.rs` reverted).
- **2312-A01** (ADR 5680). `Secret` moved to `pdf-syntax`; `viewer-core` and `pdf-transform`
  re-export it; `pdf-transform` names no application crate. The `Command::Open` trace test moved to
  `viewer-core/src/command.rs`.
- **Queue**: A01, L11 FIXED r2684; W12, E01, T04 annotated. **Ledger**: §7.7.3.2's test list gains the budget test; no status changed (§7.7.3.2, §12.5.2,
  §14.7.3, §14.8.6.2, §7.6.4.1 all as they were).
- **veraPDF**: not run, as no fixture output's bytes changed: the report is not in the file, and
  no archive fixture's root holds a role-mapped or mapped-away `Document`, the tagged change's case.
- Left for the lane: 2312-A02 (`pdf-transform`'s split), the queue's next converter mediums.

**Gates.** `final.sh` over pdf-transform, pdf-model, pdf-syntax and viewer-core, run twice. First:
rustdoc 101 on three links the move broke, conformance 100 on this paragraph's absence and the
§7.6.4.1 row's path to `secret.rs`, fuzz 0 rewriting `fuzz/Cargo.lock` (so the stamps differed).
Second, on the fixed source with equal stamps: fmt 0, clippy `-D warnings --all-targets` 0, bins
(pdf-sandbox, pdf-script-worker, pdf-transform, viewer-confined) 0, nextest `--lib --bins --tests
-j 8` under `xvfb-run -a` 6 420 of 6 420 (the manifest expecting none, audit-diff 0 against 0),
rustdoc private 0, fuzz `cargo check --bins` 0, `platform-check --lint x86_64-pc-windows-gnu` 0,
conformance 100 on this record's length alone; then `cargo nextest run -p conformance` 0 alone.
