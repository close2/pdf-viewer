# 2702 — The converter's outputs judged twice, the version walk's lookups kept, and Table 117 read

2026-12-10, `pdf-viewer-lane5` on branch `round-2702` (d5489f08d, `main`). The PDF/A validator lane.

- **Every output judged twice** (ADR 5821): `tools/archive-cross-check.py` converts every PDF of
  `doc/corpora` and `doc/veraPDF-corpus` at all six targets through `quorra-transform archive`
  (release, bounded per file), judges each output with `pdf_archive::check` (new `examples/judge.rs`)
  and with veraPDF 1.30.3 through `verapdf-census.py`'s runner, and lists disagreements by row.
  First run: 20 466 conversions, 10 170 written; ours all conform; veraPDF 10 086 compliant, 76 not
  (19 rules), 8 unparsable. Ours failed nothing veraPDF passed. Three rules were already ruled
  veraPDF's in `doc/pdfa-blocking-issues.md`, one in part; fifteen are open and handed over.
- **The version survey on `499039.pdf`** (ADR 5822): the brief's 3 s was an eight-thread figure;
  one thread reads 0.5 s. The profile put most of the walk in model lookups (`pdf_spec::object`,
  `pdf_spec::gated` after allocating the key's text; `memcmp` 21 % of samples). `Walk` now keeps
  each key's gated row and each (type, key, shape)'s candidates once per walk: 3.78 G → 2.65 G
  instructions, stage 0.5 s → 0.2–0.4 s, the survey's output identical over both corpora (3 445
  lines). A score cache was measured (2 %) and not kept.
- **Table 117** (ADR 5823): ISO 32000-1:2008 permits `/CIDToGIDMap` only in a Type 2 CIDFont with
  an embedded program; ISO 32000-2 drops the "only". So ISO 19005-2 section 6.2.11.2 needs a row
  and ISO 19005-4 does not. The row and its test were written and passed in `pdf-archive`, but they
  fail four `pdf-transform` archive tests: the converter's decision table has no answer, so three
  2b conversions become refusals. The row waits as a patch for lane 4's remedy.
- **Premises**: "nothing compares them on the files our converter writes" held in substance
  (the census runs veraPDF alone); "3 s" did not (above).

**Gates.** `final.sh` over `-p pdf-archive`, with the corpus gate (`--ignored`) and a parse of the new script added. One run: fmt 0, clippy 0, bins 0, nextest 0 (453 passed, 3 skipped; `audit-diff.py` failed 0, expected 0), doc 0, corpus 0, py 0, conf 102 — the py stage, then `py_compile`, had written `tools/__pycache__`, which the workspace's `tools/*` glob read as a member; the stage now parses with `ast`, and conformance was run again with this paragraph written: 0 (517 passed). Stamps equal. `pdf-transform --test archive` was run with the Table 117 row in: 4 failed (ADR 5823).

**Left, in order.** (1) The fifteen open rules of ADR 5821, by output count. (2) Lane 4: the Table 117 row's remedy, then the patch; the
two hand-built sources whose page `/Type` the converter copies wrong. (3) Q2193's answer, then G3–G8.
