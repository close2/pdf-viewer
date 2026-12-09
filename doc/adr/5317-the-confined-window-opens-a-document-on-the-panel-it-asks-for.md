# 5317 — The confined window opens a document on the panel it asks for, behind page one

Session 2639. Status: **accepted, built**. The ledger rows for §12.3.5.1 and §7.7.2 keep their status
(`implemented`); §12.3.5.1's gains the two tests below. Code: `crates/viewer-host/src/panel.rs`
(`Tab::at_opening`), `crates/viewer-gtk/src/confined/panels.rs` (`AtOpening`, `opening_is_due`,
`ask_the_presentation`, `take_the_presentation`), `crates/viewer-gtk/src/confined/heard.rs` (`OpensOn`),
`crates/viewer-gtk/src/confined/courier.rs` (`Batch::presentation`). Context: ADR 5189 (the panels are
asked only when shown), ADR 5301 (the files panel through the worker), ADR 1252 (Table 158's `N`),
`doc/todo/15` row 1.

## Context

The confined window asks its panels' answers only when the panel's key shows them (ADR 5189), so
nothing is asked in front of page one. Two entries ask for a panel *when the document opens*: Table
29's `/PageMode` ("how the document shall be displayed when opened") and §12.3.5.1's Table 153 `/View`,
whose default `D` says "\[t]he collection view shall be presented in details mode" and whose `H` says it
"shall be initially hidden". The confined window obeyed neither: a collection showed only after `o`.

## Decision

1. **One rule for every window**: `viewer_host::panel::Tab::at_opening(mode, collection)` — the panel
   `/PageMode` names, where it names one, and otherwise the files panel wherever a collection's
   `/View` is not `H`. **`/PageMode` first is a choice**: the two can name two panels of one notebook
   and the standard ranks neither; the catalog's entry is the document's own word on how it opens, and
   its default `UseNone` names nothing and so asks nothing against the collection.
2. **Asked behind page one.** `Event::Opened` makes the question due (`AtOpening::Due`); the first page
   put on the screen sends it with the next exchange — `Query::Opening` and `Query::Collection`, two
   small answers — and the answer shows the notebook on that panel and asks for the panels as the key
   would. Table 158's `N` then takes the page area out when the rows arrive, as before. A document that
   asks for no panel costs one exchange of two answers after page one, and asks for no panel.
3. **The reader's choice stands**: a press of `o` before the answer makes the question moot. A restart
   that reopens the same file does not ask again once answered; a file a link opened in the tab
   (ADR 5190) asks afresh.

## Consequences

- The files test of ADR 5301 no longer presses `o`: its collection (`/View C`) opens its own panel.
- The in-process GTK window still opens with its notebook shown on the contents tab and selects the
  files tab only for Table 158's `N`; it does not call `at_opening` yet, so a collection opens on the
  files panel only in the confined window. Named in `doc/todo/15`.
- Test: `a_document_opens_on_the_panel_it_asks_for` (a collection on the files panel, `/PageMode
  /UseOutlines` on the contents panel, a plain document's panels hidden and unasked) and the
  `viewer-host` unit test of the rule. Planted: an answer not acted on fails the first at "showed the
  collection's files".
