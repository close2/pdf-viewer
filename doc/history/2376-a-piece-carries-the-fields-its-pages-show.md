# 2376 — A piece carries the form fields its pages show, and a higher PDF/A claim meets a lower target

A round in the worktree `pdf-viewer-lane3`, over two owner answers of 2026-11-29. Each test was
written first; A1227's five were seen to fail on the unchanged source.

- **A1227 (review 2335 J01).** `crate::form_subset` decides, per source, which fields cross into
  an output of some of its pages: a field crosses where one of its widgets is listed in a carried
  page's `/Annots`, with its non-terminal ancestors. `split`, `merge` and `pages` refuse the rest
  and the widgets on pages left behind in the closure walk, rebuild a kept field whose `/Kids`
  lose an entry, filter `/Fields` and `/CO`, run §12.7.4.2's collision test over kept fields only,
  and name every pruned field in one warning per output, with a count of other references nulled.
  An output holding every page of its source prunes nothing, so a widgetless field survives a
  rotation (a choice, ADR 4023). Tests: `crates/pdf-transform/tests/form_subset.rs`.
- **J04** keeps its warning half; constructing the missing appearances is left.
- **A1248 (review 2341 A03).** The predicate already passed a higher claim, so no verdict moved:
  its comment now gives the reason (clause 5's levels nest), and a test runs every
  identification row a part 2 target binds over each claim (ADR 4024).

Ledger: no status changed; 12.7.4.1's row cites two of the new tests.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over `-p pdf-transform -p pdf-archive -p
conformance`; `cargo build -p pdf-sandbox --bins` 0; nextest `--lib --bins --tests` of the three
0 (2425 run, 2425 passed, 33 skipped), against an empty manifest; rustdoc `-D warnings
--document-private-items` of `pdf-transform` and `pdf-archive` 0; `cargo test -p conformance` 0;
`-p pdf-transform --test archive` 0. No public type changed: the fuzz check is not owed.

Left: J04's construction under §12.7.4.3; J09's decoded field names.
