# 2828 — The display's connection measured, and a refused replacement discarded

2026-12-12, `pdf-viewer-lane7`, `round-2828` on main `35126809f`; ADRs 6829, 6830.

- **The launch path around `EventLoop::new`** (ADR 6830, measured, nothing merged). Release
  `--trace=launch` under `Xvfb` at loads of 22 to 92. Before the connection, the only main-thread
  work is the arguments (0.3 ms), `Chrome::new` (3.6 ms) and `App::new`. The open and the
  instance already run beside it, and the instance is joined 0.2 ms after the window. Inside
  the call, `strace` shows `winit`'s libraries, the server's replies and the Compose table parsed
  twice. After it come the device (31 to 54 ms, nearly all `request_device`) and the surface's
  first configure (58 to 109 ms). The device cannot be hoisted: the adapter is chosen against the
  surface, and on this display that is llvmpipe, because the RX 580 has no DRI3 presentation.
  `Chrome::new` on a scoped thread across the connection read, as quickest of nine to first present,
  435.2 against 434.1 ms and then 526.7 against 493.8 ms (A main, B the overlap). The medians
  disagreed in sign. It saves at most 3.6 ms, which is inside the noise, so it was reverted.
- **A refused replacement is discarded at once** (ADR 6829). `Provider::written` answers
  `Result<(), Unwritten>`. A replacement that the core refuses at its close is
  `Unwritten::Discarded`, and the projection removes the file from inside the close notification
  with `PrjDeleteFile` and `PRJ_UPDATE_ALLOW_DIRTY_DATA`. The name then reads the page again
  instead of shadowing it until `clear`. A refused copy under a new name stays `Kept` (ADR 6749).
  The log sentence names which of the two happened. New tests:
  `writes.rs`'s `a_replacement_the_core_refuses_at_the_close_is_discarded`, on every platform, and
  `projected.rs`'s `a_replacement_refused_at_its_close_leaves_the_page_readable`, which passed on
  the notebook alongside 18 other projection tests. On the notebook,
  `a_confined_worker_answers_the_projection` failed on `app_container: false`. That worktree's
  build directory grants no container, and no file of this round touches confinement.
- **Ledger**: no clause touched. **Owner audit files**: none edited. `doc/todo/35` item 1 states
  the discard.

**Gates.** `final.sh` (`-p windows-projection -p pdf-projfs`; added: the launch gate with
`launch_heap`, the window gate, fuzz). Run 1, stamp `93b133d332375d73`: fmt 0, clippy 0, bins 0,
windows 0, nextest 0 (24), doc 0, conf 100, launch 101, window 0, fuzz 0; conf's one failure
was this paragraph's placeholder, and conformance alone after writing it 0 (540). Launch's
three were `bug1815476.pdf`'s counted figures below their bands (frame 44 336 k instructions against
44 830, anon peak 25.2 MiB against 33.0, heap 27.8 MiB against 33.3). No viewer or render code
changed: main's drop, likely the bilevel reductions in `53a00f69d` and `a932a86c4`. The window gate
was not judged at load 83: 217.99 and 0.51, both inside. Audit diff: 0 against 0.

**Left**: retake `bug1815476.pdf`'s three counted launch bands against main. Read the connection on
a desktop with DRI3 and a session's compose table. Retake the window-stages band at a load under 32.
