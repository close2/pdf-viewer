# 2448 — The next page is read while the reader looks at this one

2026-12-01, worktree `pdf-viewer-lane5`. The owner's A1203, second half: idle-time cancellable
interpretation of page N+1, page N-1 kept, both turns measured. ADRs 4227 (the read ahead and its
pricing), 4228 (the kept pages and the memo) and 4229 (the gate) have the argument and the figures.

- **Priced first.** Main's turn walk: a forward turn's interpretation is 0.2 ms on the row whose
  pages share their images (ADR 3999's memo) and 2 to 178 ms elsewhere, 64.9 to 88.3 of the image
  rows' 77 to 128. It saves something on every row, so it was built.
- **Built.** `pdf_model::progress::Speculation`: a cancel the operator loop asks at the check the
  list's budget rides, carried to a divided page's pieces; under it the document memo marks nothing
  it finds as used and keeps only into free room, marked oldest. `viewer-core`: `Viewer::read_ahead`
  hands the next page out once every page on the screen is presented, `handle` cancels it on any
  command, `read_ahead_done` keeps it; `open::kept` holds it and the page just left, against the
  memo's budget, page left first, both dropped by `stale`. `quorra` reads ahead where its loop rests,
  once per frame presented.
- **The gate.** The launch gate's page-turn child measures `turn_ahead_ms` and `turn_back_ms` on a
  viewer of their own after `turn_ms`; printed, bands not yet taken.
- **Figures** (launch documents, alternated with main in one clock hold, loads 9 to 20): forward
  onto a page read ahead 8.8 to 12.3 ms against 11.8 to 16.4 cold; back onto the page just left 3.9
  to 9.0 ms.
- **Found on the way.** The quota of the fast disk filled while four lanes built: the nextest run's
  links died of `Bus error` and mold's "Disk full?", which read as a build failure. `quota -s` first.

Ledger: no row moves; nothing a page draws changes (a kept or read-ahead page draws the list its
own read draws, `a_turn_onto_the_page_read_ahead_interprets_nothing`).

**Gates.** Over `-p pdf-model -p viewer-core -p viewer-host -p viewer-confined -p viewer-ui`: fmt
0, clippy `-D warnings --all-targets` 0, workers' `--bins` 0, nextest `--lib --bins --tests` 4873 of
4873, rustdoc of `pdf-model`, `viewer-core`, `viewer-ui` 0, fuzz `check --bins` 0, `cargo test -p
conformance` 0 once the repair census's three `unwrap_or` stamps became `if let`. The turn walk, two
runs an arm alternated: all 36 figures inside their bands in each.

Left, in order: the cold forward turn on WTPDF read 14.9 to 16.4 ms against main's 14.2 to 14.5 in
three children an arm, a miss until the six-alternation A/B queued as `r2448/ab2.sh` clears it; the
counted launch; bands for the two new figures; the toolkit windows, the confined worker and the C
ABI taking the read ahead; reading the next page of a two-page spread's second page too.
