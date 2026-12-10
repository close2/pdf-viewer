# 2696 — The validator fuzzed and timed, and the sieve emptied

2026-12-10, `pdf-viewer-lane5` on branch `round-2696` (55142b4bd, `main`). The PDF/A validator lane.

- **A fuzz target for `pdf_archive`** (review 2366's Z08, validator half; ADR 5773): `fuzz/fuzz_targets/
  archive.rs` opens the input under `Limits::DEFAULT` and runs `check` at all six targets and the
  version survey. It asserts three properties: a report judges exactly the binding rows in order, a
  failure counts at least the places it names, and the survey stays within `VISITS`. Its seeds come
  from `seed_page.py archive` (`document`'s shape) over the population and `doc/veraPDF-corpus`.
  `doc/verify.md` has its line. A bounded run on this machine (`-s none`, `-fork=4`,
  `-timeout=60`, 707 seeds from the two corpora) lasted 1217 s: 20 627 executions, cov 31 707,
  ft 116 110, **no crash, timeout or OOM**, so no regression test is owed. The assembly suite's
  half of Z08 belongs to the converter lane (`pdf-transform` moves in 2312-A02).
- **The validator's cost** (ADR 5774): `examples/corpus_cost.rs` times every file of
  `doc/veraPDF-corpus` and `doc/corpora` at all six targets, stage by stage. At 8 threads the six
  JPEG 2000 rows (section 6.2.8.3) cost 65–68 s each, 398 s of 972 s. `for_each_jpeg2000` asked
  `image_stream`, which runs every filter in front of the codec, of every stream, only to learn
  that the codec was not `JPXDecode`. It now asks `image_codec` first, which decodes nothing.
  Checking fell from 972 s to 308 s (wall 122 s → 44 s); one thread on the five dearest files went
  from 125.0 s to 46.5 s. The cost left is shared work done once: the content survey, `read_whole`
  (charged to `no-encryption`), the hexadecimal spans and the version survey.
- **The sieve's last rows** (ADR 5775): the twelve zero-reach rows were read in both editions and
  added to `READ_IN_BOTH`. No verdict moved. One cited number had moved unseen: ISO 32000-2's
  12.7.4.1 is 2008's 12.7.3.1, and both editions title it *General*. The citation test now
  prefixes a *General* title with its parent's. It failed first on that one number, and the
  `SHIFTS` row was added. `--count`: differ 12 → 0, uncited 14 (ADR 5741's reasons).

**Gates.** `final.sh` over `-p pdf-archive` plus the fuzz check, the `archive` target's clippy, and
the `pdf-archive` corpus gate (`--ignored`, so nextest does not run it). The first start was stopped
a minute in to add the corpus stage. The single full run: fmt 0, clippy 0, bins 0, nextest 0 (452
passed, 3 skipped; `audit-diff.py` failed 0, expected 0), doc 0, corpus 0 (`over` 0 in all 27
clauses), conformance 0, fuzz 0, fuzz_clippy 0, stamps equal. Conformance was run again after
this paragraph was written.

**Left, in order.** (1) The version survey on `govdocs1-error-pdfs/error_set_1/499039.pdf` (3 s),
read with a profile. (2) The fourteen uncited rows, a tool question. (3) Table 117's wider
`/CIDToGIDMap` ground, which may be a row of its own. (4) Q2193's answer, then G3–G8.
