# 2720 — Seven moved pages judged by their clauses, and the teaching walks given a stamp

2026-12-10, `pdf-viewer-lane7` on branch `round-2720` (`83bec5871`, `main`). ADRs 5965, 5966.

- **The seven `raster_golden` moves (ADR 5965).** A scratch probe printed each page's list digest,
  reports text, raster digest and PNG at the golden's commit `0572826d4`, at main, and at the
  bisection's commits. `45e2e1d3e` (round 2506, ADRs 4342/4343) moved six: five reports-only
  (`checkbox-bad-appearance`, `checkbox_no_appearance`, `issue15557`, `issue7446`,
  `poppler-395-0-fuzzed`), where `Unsupported::Annotation` now names its object; and
  `PDFBOX-3148-2-fuzzed`, whose truncated widget stream shows no text and whose `/V` is now laid
  out from Table 224's owed `NeedAppearances` in a substitute for its undecodable `/FontFile2`
  (161 pixels: "1" to "4" where nothing was). `f9cb40cf0` (round 2670, ADR 5565) moved
  `bug1743245`: a 0.158-pixel hairline at x = 0.158 no longer clamps its off-page pixel into
  column 0 (588 pixels, 57 → 87, the on-page share alone, §10.7.4), plus 29 one-level pixels where
  two edge-crossing horizontals meet verticals. Each move follows its commit's decision and its
  clause; none is a defect. The seven lines were regenerated (`PDFVIEWER_RASTER_GOLDEN=update`:
  held 967, moved exactly those 7).
- **A2193's stamp gate (ADR 5966)**, check 8 of `tools/conformance/tests/teaching.rs`, in
  `teaching/stamps.rs`: a stage's dependencies are the paths its Maintenance note names, read
  with check 1's rule; `doc/teaching/stamps.tsv` holds walk, stage, file and an FNV-1a 64 hash
  (CR before LF removed; the crate takes no dependency); a stamped walk fails on a moved hash, an
  unstamped file, or a stale stamp, naming the stage and the `TEACHING_STAMP='<walk>#<stage>'`
  command. `UNSTAMPED` lists the walks whose G3–G8 re-read has not landed: **all six**, so the
  file holds a header only. The calibration plants a change in a tree of its own and fails only
  that stage. A second test holds every walk's notes stampable now (one stage per diagram).
  Asking to stamp a listed walk is refused. Each walk's *Keeping this document true* says so.
- **Leftover (2)**: `pdf-font`'s `program.rs` said "six CJK glyphs" of `issue13316_reduced.pdf`;
  the content shows five codes (ADR 0157), and it now says five.

**Gates.** One `final.sh` over `pdf-font`, `pdf-model`, `conformance`, worked in
`~/scratch/agent/r2720/` (stamps equal): fmt 0, clippy 0, Windows lint 0, bins 0, doc 0, golden walk
0 (held 974, moved 0); nextest 100 (4533/4535; audit difference 2 against 0, both this record's own
form, fixed) and conf 100 for the same two; conformance re-run on the final source.

**Ledger**: no row moved; no clause's code changed. **Left, in order.** (1) The census figures and
history sentences in eight ledger notes (§8.9.7, §9.4.2, §9.6.2.1, §9.7.4.2, §9.7.5.2, §9.9,
§11.4.7, §11.6.5.2), as round 2716's helpers listed them. (2) G3-page's re-read, the first to
stamp, taking its walk out of `UNSTAMPED`. (3) §7.9.4's `code` list. (4) Q2215.
