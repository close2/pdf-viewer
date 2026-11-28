# 2304 — XFA's merge is built first, and page one affords it

Lane `gwg`. This is the first round of `doc/todo/78`, XFA's dynamic half, started by the owner's
A1122. ADRs 3917, 3918 and 3919.

- **The merge, first slice** (`pdf_model::xfa::merge`, ADR 3917), in `consumeData` mode. It covers
  instances by `occur`: `initial` in an empty merge, `min` and further matches below `max` with
  data (XFA 3.3 pages 337–346). It binds by name (181, 185, 198, 200), takes the direct and then
  the ancestor match (181–185), and makes transparent containers (193–194). It reads `bind`'s
  `once`, `none`, `global` and `dataRef` (176, 199–200, 349), both exclusion group formats
  (196–197), the three `subformSet` relations (349–353) and `xfa:dataNode` (150). There are 28
  tests, most of them XFA 3.3's worked examples (9.3, 9.5, 9.6, 9.7, 9.8, 9.10, 9.17, 4.50, 4.53,
  4.58, 4.63). The defaults of `occur` are a reading, since pages 339 and 786 disagree with pages
  263, 340, 341 and 357. Entry points are `FormDom::merge`, `xfa::merged(document)`, and
  `FormDom::from_xdp(bytes)` behind the new `xfa_merge` fuzz target, with a node budget of 2¹⁸.
  `todo/78` section 4a names the second and third rounds' pieces. The greedy indirect match is
  declined out loud, and nine of the 62 sampled forms reach it.
- **Page one's cost** (`examples/xfa_merge_cost.rs`, ADR 3918, `todo/78` section 6), over the 64
  flagged documents held or fetched. Medians and worst cases: today's page one takes 1.17 / 2.62 ms;
  `xfa::merged` takes 6.97 / 53.07 ms, of which the merge alone is 0.10 / 6.17 ms; memory rises
  4.16 / 26.29 MiB. The merge fits. Reading the packets is the cost, page one cannot defer it, and
  it runs on a worker beside device bring-up. Nothing is wired onto the launch path.
- **Scripts at `off`** (ADR 3919). The merge runs no script at any level and keeps the template's
  `presence`, which leaves binding alone (page 68). `unrun_initializers` counts what did not run,
  for the window's sentence.
- **Gate findings fixed on the way**: `repair_census` wanted `// not a repair:` on four fallbacks,
  and `spelled_ordinals` refused a round number in `todo/78`. Rustdoc refused bracketed quotes, and
  XFA 3.3 is never quoted (RFC 0011), so every XFA quotation became a paraphrase.

**Gates.** All over `-p pdf-model -p xfa-barcode -p viewer-core -p conformance`:
- fmt 0, clippy `-D warnings --all-targets` 0;
- `cargo build -p pdf-sandbox --bins` 0, nextest `--lib --bins --tests` 4390 of 4390 on the final
  source, with failures equal to `expected-failures-current.json`'s (none);
- rustdoc `-D warnings --document-private-items` of `pdf-model` 0, `cd fuzz && cargo check --bins`
  0, `cargo test -p conformance --no-fail-fast` 0.

**Launch** (`state.sh --round 2304 launch`): exit 0. Six documents, 36 figures banded, none
outside; nothing reaches the launch path.
