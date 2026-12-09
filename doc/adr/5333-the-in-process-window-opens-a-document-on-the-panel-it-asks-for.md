# 5333 — The in-process GTK window opens a document on the panel it asks for, and on none where it asks for none

Session 2641. Status: **accepted, built**. The ledger rows for §12.3.5.1 and §7.7.2 keep their status
(`implemented`) and gain the tests below. Code: `crates/viewer-gtk/src/host/panels.rs`
(`open_on_the_asked_panel`), `crates/viewer-gtk/src/host.rs` (`opening_mode`, `show_the_page_mode`),
`crates/viewer-gtk/src/host/window.rs` (the splitter built without its panel). Context: ADR 5317 (the
rule, and the confined window's half), ADR 0526 (`o`), ADR 1252 (Table 158's `N`).

## Context

ADR 5317 put the rule in one place — `viewer_host::panel::Tab::at_opening(mode, collection)`: the
panel Table 29's `/PageMode` names, and otherwise the files panel wherever a §12.3.5 collection's
Table 153 `/View` is not `H` — and the confined window obeyed it. The in-process GTK window did not:
it built its splitter with the notebook in it, so every document opened with the panel shown on the
contents tab. Three cases were wrong, each confirmed by a test that failed on the old window: a
document that names no panel (Table 29's default `UseNone`, "\[n]either document outline nor
thumbnail images visible") showed the contents tab; a collection under `/View` `D` opened on the
contents tab, not the files; and a collection under `H`, whose view "shall be initially hidden",
showed the panel. The two `/PageMode` cases already held, because `show_page_mode` selected the tab.

## Decision

1. **The same rule, read where the answer already is.** `Tab::at_opening` reads the collection, and
   the window asks `Query::Collection` as it builds its panels, straight after the catalog is
   obeyed. `show_the_page_mode` keeps Table 29's mode in `opening_mode`, and
   `dedicate_to_the_collection` hands that answer to `open_on_the_asked_panel`, which takes the mode
   once and sets `panel_wanted` and the tab. So the collection is not asked a second time, and no
   question is added in front of page one.
2. **The window starts with no panel.** The splitter is built without its start child and
   `panel_wanted` starts `false`. A document that names no panel costs the opening no change of
   layout, and one that names a panel gets it put in by `apply_chrome`, as `o` does.
3. **Taken once per opening.** A tab brought back to the front keeps the panel its reader left it
   with: `opening_mode` is set only by `obey_the_catalog` for a document in front, and is consumed by
   the next panel build.

## Consequences

- Every in-process GTK document that names no panel now opens without one. That is Table 29's
  `UseNone`, and it is what the confined window does. `o` and the menu entry still open it.
- `viewer-qt` and the C ABI's window are not changed by this ADR. Whether they read `at_opening` is
  `doc/todo/30`'s question.
- Tests: `host::opening_panel_tests`, one per case (none, `UseOutlines`, `UseThumbs`, a collection,
  a collection under `H`, `/PageMode` before the collection). Three of them failed before the change.
  Planted: swapping `at_opening`'s order fails its `viewer-host` unit test.
