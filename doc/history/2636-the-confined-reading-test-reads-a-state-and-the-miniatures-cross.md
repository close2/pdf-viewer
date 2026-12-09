# 2636 — The confined reading's test reads a state, and the miniatures cross a page at a time

2026-12-09, `pdf-viewer-lane5`, branch `round-2636` on round 2632 (`774a1bfd1`) over main `f765c0b52`.

- **The flake (ADR 5293)**: `the_reading_through_the_worker_is_the_in_process_reading` waited for
  `heard.has_reading()`. `Heard` is one exchange's answers. Any exchange after the reading's replaces
  them, and nothing asks again until the page, the viewport or the tree moves. A probe on the
  unfixed test showed what happens under load: another test's window on the shared `xvfb-run` display
  sends this window an enter at the screen's middle, so `Pointer Moved` goes out at (640, 512) and its
  answer replaces the reading's. The test now waits until a reading has been published and nothing is
  out. It then compares the reading the window gave the bridge (`Speaking::published`, test builds
  only) with `reading_of(&viewer)`, which the window's `speak` also uses. Load instrument: eight busy
  loops pinned with the test to CPUs 28–31, and four other confined test modules on the same display.
  Before: 3 of 6 runs failed at the guard. After: 20 of 20 passed.
- **§12.3.4's miniatures (ADR 5294)**: the page list stands in the confined notebook. A row GTK binds
  answers `Busy` and puts its page in `wanted_pages`. The next batch carries those pages, and the
  courier asks `PageLabel` and `Thumbnail` for each. The row is then `viewer_host::page_entry` over
  `Heard`, the function the in-process row calls, which now reads `&dyn Answering`. `pages::bind`'s
  existing retry draws it. Activating a row sends `GoTo(Index)`. Test:
  `confined::tests::panels::a_page_s_row_through_the_worker_is_the_in_process_row` (labels, page one's
  `/Thumb` sample for sample, page two's absence, the turn). Planted (no `Thumbnail` asked): it fails
  with `left: None`.
- **Not built**: §7.11.4's files panel, the launched non-PDF's hand-over, and the import fetched from
  a URL. The round's handover has a plan for each. Neither `round-2631` nor
  `round-2632` has merged, so `runnable.rs` waits.
- Ledger: §12.3.4 stays `implemented`, and the confined code and its test are added to the row.

**Gates.** Over `-p viewer-host -p viewer-gtk`: fmt 0, clippy `-D warnings --all-targets` 0. Bins
(`pdf-sandbox`, `viewer-confined`) 0. Nextest `-j 8` under `xvfb-run -a` of those two crates and
seven dependants: 2221 of 2221. The rest of the gates are in `r2636/gates.log` and the message.

**Trap.** A probe added with `eprintln!` and formatted by `cargo fmt` is no longer one line, so
`sed '/PROBE/d'` leaves a broken function behind. Remove a probe by its block, or keep it unformatted
until it is removed.
