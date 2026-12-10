# 2695 — The base layers' departures re-argued, and an aliased mark drawn on the page's grid

2026-12-10, worktree `pdf-viewer-lane3`, branch `round-2695` on main `2072c3a47`. The brief's three
departures, bottom-up. ADRs 5765, 5766, 5767; Q2196.

- **§7.4.9, CIEJab (ADR 5765).** Premise read in the held T.801: Table M.25 defines 19 only by
  reference to CIE 131; M.11.7.4.2 gives the integer-to-Jab map and no viewing conditions, and no
  held text defines CIECAM97s's inverse. Not doable properly: re-priced as two missing inputs (the
  model, unheld by A348; the conditions, which the `EP` field cannot state). `departed` stands.
- **§7.5.5, `/Size` (ADR 5766).** ADR 2346's ground re-read against principle 5 and found not to
  hold (rebuilds are §C.4's licence; the lost page is the producer's; ADR 2362 closed the writers'
  hazard). Built `Section::ignoring_past_size` with two tests from the sentence, both passing; the
  owner's audit test `an_explicit_current_entry_past_size_is_retained_by_the_chosen_departure` then
  failed, so the change was taken back and kept as a patch beside this round's files, and Q2196 asks.
  `departed` stands, its note current.
- **§10.7.4, aliased marks past the range (ADR 5767).** `scan::aliased`: the path mapped by the
  page's matrix, flattened in `f64`, a pixel painted where its centre is inside, each row's crossings
  from the page's vertices alone; taken by `fill`, `fill_rectangles`, `stroke` and `mask_fill` where
  the range withdrew asked-for anti-aliasing. **Failed first**: `aliased_past_the_range.rs`, 12 of 12
  strip divisions and 18 of 18 windows of a 40 000-pixel page; after, none.
- **`evince-1013-0` at 1:1** (136 005 × 1 453), a temporary `pdf-model` example (removed), before
  (record 2687) → after: three strips 7 203 → 0; seven strips 9 762 → 0; a one-row window 14 → 0;
  a one-column window 0 → 0; a 68 002 × 726 window 20 034 → 12 (another cause, not read here).
- **`poppler-57-0` at 0.25**, same probe: strips 0 and 0, windows 0, 0 and 4 — unchanged; its 4
  interior pixels were not reached this round.
- **Trap**: an audit test that pins a departure is the owner's decision written as code; read the
  row's tests for `chosen_departure` before building the construction that ends it.

**Gates.** One run on the final source (stamps equal), `-p render-cpu` (the pdf-syntax change was
taken back): fmt 0; clippy `-D warnings --all-targets` 0; `platform-check --lint x86_64-pc-windows-gnu`
0 (added: `tools/round.sh` owes it); `pdf-sandbox --bins` 0; nextest `--lib --bins --tests` under
`xvfb-run -a` 312 of 312, audit difference 0 against 0; rustdoc 0; conformance exit 100 on this
record's own two lines (gate statuses, a path outside the tree) and ADR 5766's path, fixed, then
`records` and `evidence` 0. `fuzz` not owed: no public type changed. I worked in `~/scratch/agent/r2695/`.

**Ledger**: §7.4.9 `departed` before and after (ADR 5765 in the note); §7.5.5 `departed` before and
after (ADR 5766, Q2196); §10.7.4 `departed` before and after (`scan/aliased.rs` and two tests added).
**Left**, in order: Q2196's answer and the patch; `evince-1013-0`'s 12 window pixels;
`poppler-57-0`'s 4 window pixels; aliased-by-request renders still take the library's converter.
