# 2632 — The confined window prints through its worker

2026-12-08, `pdf-viewer-lane5`, branch `round-2632`, fast-forwarded onto main `f765c0b52` (which holds round 2630).

- **Printing (ADR 5261), `doc/todo/15` row 1's first item.** Both GTK windows now run one dialogue.
  `run_the_print_dialogue` asks a `PrintingWindow` for what only the viewer can answer, and the
  in-process window keeps its hold in `begin-print`.
  In the confined window:
  - The courier asks `Preferences` and every page's `PrintSize` in the exchange that carries the grant.
  - The first `draw-page` defers. The courier then counts every chosen page's losses as each `PrintPage`
    answer crosses, and drops each list once counted.
  - `viewer_host::printing::hold_counted` decides at the reader's `--print-losses=`, which
    `Confining::print_losses` now carries.
  - A refusal cancels the operation and then finishes the deferred page.
  - Pages that pass are drawn as `PrintingPage::crossed` off GTK's thread, painted and finished.
    Escape stops the page drawing.
  - While the job runs, every input except Escape is held, and the hold is said.
  - A dead worker refuses the job.
  `viewer_core::PrintPage::losses_of` is the losses rule, and `losses()` now calls it.
- **Tests** (`confined::tests::printing`) raise the job's signals on a sheet that records what was done
  to it, because GTK finds no printer under Xvfb. They claim this window's half: the sizes crossed with
  the grant, and the count and the level decided the hold. They also claim that a refused job is
  cancelled, then finished, and paints nothing, and that a page let through is painted at 1250×1250.
  That GTK then sends nothing rests on GTK's source. Planted (the cancel dropped): the refusal test fails.
- **Not built**: the miniatures and the files panel, the launched non-PDF's hand-over, and the import
  fetched from a URL. `round-2629` has not merged, so `runnable.rs` waits.

**Gates.** Over `-p viewer-core -p viewer-host -p viewer-gtk`: fmt 0, clippy `-D warnings --all-targets`
0, rustdoc private 0 each. The `pdf-sandbox` and `viewer-confined` bins built: 0. Nextest `-j 8` under
`xvfb-run -a` of those three crates and seven dependants: 2217 of 2218. The failure was
`confined::tests::speaking::the_reading_through_the_worker_is_the_in_process_reading`, which ran out its
two minutes while the C-program tests ran. It passed in `cargo test -p viewer-gtk --lib` (94 of 94) and
alone. Conformance failed once on a comment of this round naming a round, which was fixed; it then
passed. The base moved after these gates; the gates were re-run on it (`r2632/regates.log`).

**Left, in order.** The rest of todo 15 row 1: the miniatures and the files panel, the launched
hand-over, the import's fetch. Then row 2, then `--confined` as the default.

**Trap.** A comment that cites a round is caught by `round_numbers`. Cite the ADR, even for a fact a
round found.
