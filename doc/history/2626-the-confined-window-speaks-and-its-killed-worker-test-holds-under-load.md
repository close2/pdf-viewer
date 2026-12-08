# 2626 — The confined window speaks to assistive technology, and its killed-worker test holds under load

2026-12-08, `pdf-viewer-lane5`, branch `round-2626` on round 2623 over main `1b9b7f9a2`.

- **The flake (ADR 5213)**: `a_worker_killed_mid_page_is_replaced_at_the_readers_view` spent 49.3 of
  its 49.9 s alone waiting for a 500 × 700 resize held behind the worker's whole draw of the
  hostile page at GTK's first size. It now kills the worker drawing GTK's size and asks for no
  other size. With eight busy loops pinned to its four CPUs, three runs passed in 0.9–1.5 s. The
  orchestrator's regate of round 2622 failed on `saving::the_first_stating_save_asks_once_through_the_worker`
  (`RefCell already borrowed`), which round 2623 fixed, not on this test.
- **Accessibility (ADR 5214)**: `Reading::of`, `Showing::of` and `viewer_host::clicked` take
  `&dyn Answering`, so `viewer-accessibility` reads `viewer-host`. The six questions cross with a
  batch that wants them (`Batch::reading`) after the first frame, a page, viewport or place change,
  or a command `republishes` names; `Heard` holds them. `Structured` carries `drawn`, an untagged
  page's text, which `Reply::Accessibility` had lost. A client's click goes out as the batch's
  pointer and is carried out on the worker's `FieldAt` answer.
- **Test**: the reading from the worker's answers equals the in-process reading, untagged text
  included, before and after a client's click ticks a check box. Planted: `drawn` not encoded, and
  the toggle not sent — each failed it.
- **Printing not reached**: `doc/todo/15` row 1 now says what GTK's synchronous `begin-print` and
  `request-page-setup` need from a worker GTK's thread never waits on.

**Gates.** Over `viewer-accessibility viewer-confined viewer-host viewer-gtk viewer-qt viewer-ffi
viewer-ui`: fmt 0 after one pass; clippy `-D warnings --all-targets` 0; gnu lint 0; `pdf-sandbox`,
`pdf-media-worker`, `pdf-transform` and the seven crates' bins 0; nextest `-j 8` under `xvfb-run -a`
1 310 of 1 311 — `page_one_s_marks_are_drawn_on_the_graphics_device` passed, then its process died
of `SIGSEGV` at exit, on the hardware adapter. It passed 5 of 5 alone and 10 of 10 under the
busy-loop instrument, so it is not attributed. `cargo test -p viewer-gtk --lib` 92 of 92; rustdoc
private of the four touched crates 0; `fuzz` check 0; conformance 0 after `git add -N`.

**Left, in order.** (1) The exit `SIGSEGV` above, found rather than retried: the bridge's thread and
the device are both alive at exit in that test. (2) Printing, as todo 15 row 1 states it, then the
miniatures and the files panel, the launched hand-over and the import's fetch. (3) Media, scripts,
the archival conversion and a fresh encryption; then `--confined` as the default.

**Trap.** A test that waits for a command it sent is waiting for every batch in front of it.
