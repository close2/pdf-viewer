# 2753 — The superlatives over a growing population read, and the unread held at zero

2026-12-10, `pdf-viewer-lane7`, `round-2753` on main `b913aa950`; ADR 6229.

- **The population**: `tools/superlatives.py` listed 70 sentences (31 `oracle.rs`, 3 `corpus.rs`,
  36 ledger notes), 70 asserting and 0 deferring. Each was read in place.
- **Cut or rewritten as what is** (the reason or trap kept, its rank or count gone): `oracle.rs`'s
  "tenth and eleventh time" history, "first and twelfth of sixty-eight", "six for seven", "the
  largest single fall this list has had", "25.7× ahead of anything else on the list", "the tightest
  pair this group has measured", "the smallest page in this file", "31 of its 48 pages" (to ADR
  0647) and eleven more of the same shape. The widened rules found four more ("the widest margin on
  the list", "the tightest three-way agreement any page in this bucket has produced"…), all
  rewritten. `raster_golden.rs`'s "the population's worst" became one page's worst. Ledger notes of
  §10.7.4 (`departed`), §10.7.5, §12.6 and §14.8.6.2 (`implemented`) ranked over the corpus or the
  tree, and each now names its member or its ADR. Statuses are unchanged.
- **False positives, fixed in the tool**: a bare "ever" (negative polarity or frequency, eleven
  notes), positional "first" (thirteen notes, four `oracle.rs` sentences), possessive scopes, quantity
  names and defined terms, a ladder as a population, and a quantifier's "not yet". Every rank word in
  a sentence is now tried, which is how the four missed hits were found. There are 23 planted
  sentences under `--self-test`.
- **Read and kept** (`READ`, six, each with its reason): `corpus.rs`'s heading and two trap or rule
  sentences, and three ledger notes: one deferring to `token_window_census`, and two whose "so far"
  is a moment inside one scope's painting.
- **The gate**: `--gate` and `tools/conformance/tests/superlatives.rs` hold unread hits and stale
  `READ` entries at zero. `tools/state.sh superlatives` prints the read count. ADR 6229 amends ADR
  1427's "never a gate".
- **Owner audit files not edited.** Memory peaks in notes left, as the brief said.

**Gates.** `final.sh` (`-p pdf-model -p conformance`, with the audit difference added), one run on
the final source: fmt 0, clippy 0, bins 0, rustdoc 0. Nextest 100 (4027 of 4029 passed) and
conformance 100 (533 of 535 passed), with the same two failures in each: this record's first Gates
paragraph, which named a path outside the tree and no exit status. Audit difference 2 new against 0
expected, both those two. After this paragraph was rewritten, `records` and `evidence` were rerun
alone and both exited 0. The run did not rerun them; it was written after it.

**Left**: corpus counts in ledger notes that are not superlatives (§14.8.2.5.2's 295 annotations,
§14.8.2.6.2's 2392 separators, §8.4.3.5's 116 crawled pages) are `--bin undenominated`'s class, not this gate's.
