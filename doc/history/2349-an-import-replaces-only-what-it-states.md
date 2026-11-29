# 2349 — An import replaces only what it states, a hidden layer hides interaction, a page label is bounded

A fix round in the worktree `pdf-viewer-lane3`, over reviews 2343 (C01 to C04) and 2340 (O03).
Each finding's test was written first and seen to fail on the unfixed source.

- **2343-C01.** An FDF or XFDF field that states no `/V` now replaces no value (ADR 3965, which
  supersedes ADR 2816 section 6 and answers review 1983's open decision on ADR 0090). A person's
  entry stays and takes the import's flags; an earlier import's value and entries stand where the
  later one states nothing (`FlagChange::then`); a reset's `/DV` is carried in; otherwise the
  file's `/V`, which a save leaves alone. `set_field`'s read-only test now reads an import's flags
  too. The XFDF unit test that pinned removal is renamed and re-argued from XFDF 3.0's content
  model; `tests/forms_data.rs`'s removal test is replaced by six tests.
- **2343-C02.** `annotation::present` asks the view's own optional content configuration
  (`AnnotationView::layers`), so a link or widget on an off layer is neither followed, reached nor
  focused, and `form::fields` omits it, so no host control shows it (ADR 3966). The NOTE the review
  cited is §8.11.3.1's, not §8.11.4.5's.
- **2343-C03, C04.** The import reads a value back through the inverse of §12.7.5.4's export value
  and Table 230's `/Opt` (ADR 3968): export then import is identity for both.
- **2340-O03.** A page label's numeric portion is bounded by value per style — Roman to 3999,
  letters to 64 repeats — and written in decimal past it, logged as the new
  `model/page-label-past-a-bound` (mapped in `pdf-archive` as a bound of this reader; ADR 3967).

Ledger: no status changed (12.7.8.3.2, 8.11.3.3, 12.4.2 stay `implemented`); their test lists gained
the new tests.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over `-p pdf-model -p pdf-archive -p viewer-core` 0;
nextest `--lib --bins --tests` of the same set 0 (4330 passed, 0 failed, the manifest's 0 expected);
rustdoc `-D warnings --document-private-items` of pdf-model and pdf-archive 0; fuzz `cargo check --bins`
0; `cargo test -p conformance` 0 after this record; launch 0 (6 documents, 37 figures banded, 0
outside). Turn not run: the page path is unchanged but for one dictionary lookup per widget.

Left: review 2343's C05 to C12 (XFDF multiple values and rich values, FDF string markers, submit
details, the print overlay, documentation); a flags-only import that changes a drawing flag keeps
the producer's appearance rather than constructing one.
