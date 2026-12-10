# 2738 — A form that ends inside a path is read once, and the save writes a template page

2026-12-10, `pdf-viewer-lane7`, `round-2738` on main `c4f3ead8b`; ADRs 6109, 6110; Q2239.

- **The deep chain** (ADR 6109). Measured in `pdf-model`'s interpreter: the cost of round 2731's
  plant is time, not memory: 2.7 µs a placement, doubling a level, memory about a kilobyte a
  level (130 KB at sixteen). The 2.9 GB was not reproduced there. The chain was read whole because
  a form the stream ends inside a path was not decided once (ADR 4075), though `n` and a stream's
  end leave the same nothing. `markless::scan` now admits it. `hostile_form_chain.rs`: forty levels
  was killed at its deadline before (`scratch/agent/r2738/failing-first.log`) and takes 10 ms now
  (peak 182 KB). The viewer's page and the redaction's walk share this interpreter and this reading.
- **Not bounded, asked** (Q2239): a fan-out that sets state ADR 4075 does not admit (`0 g`, `gs`,
  an empty marked section) still costs exponential time and keeps nothing. ADR 1809 §4 is the
  owner's ruling that such a run is the person's to stop, so no work budget was added against it.
- **§12.7.8.3.3's page in the save, built** (ADR 6110). The tree splice moved from
  `pdf_transform::update` to `pdf_model::page_tree_edit`, and both writers call it. `count_of` uses
  `crate::page`'s own walk, so the restated `leaves_under` is gone. `ViewState::save` writes each
  appended page after the last page. A page of this document gets its inherited entries made
  explicit and `/Type /Page`; a carried page gets its streams numbered. A named page's `/Annots`,
  `/StructParents` and `/B` are left out and named on `Written::appended_without`. Three save tests
  failed first (`failing-first-save.log`).
- **Ledger**: §12.7.8.3.3 `departed` before and after, now on the renaming only; §8.10.1
  `implemented` before and after, with the new test.
- **Owner audit file not edited**: `viewer-core/tests/fdf_pages_import_audit.rs` still says in a
  comment that the save writes no appended page.

**Gates.** `final.sh` (`-p pdf-model -p pdf-transform -p viewer-core`, with fuzz, the Windows lint and
the corpus and golden walks added) twice. Run 1: conformance 100 on four tests (repair census on four
defaults in `page_tree_edit.rs`, this paragraph, a round number in a comment, three ledger tests that
moved), each fixed. Run 2 on the final source: fmt 0, clippy 0, bins 0, nextest 0 (4766 passed),
rustdoc 0, fuzz 0, Windows lint 0, walks 0, audit difference 0 against 0, conformance 100 on this
paragraph alone, run alone after it.

**Left**: Q2239's answer; the template's widgets under new names (Table 252's `/Rename`).
