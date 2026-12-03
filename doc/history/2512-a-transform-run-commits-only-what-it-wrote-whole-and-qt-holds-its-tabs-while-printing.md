# 2512 — A transform run commits only what it wrote whole, and Qt holds its tabs while printing

A building round on main at `504b53035`, in the worktree `pdf-viewer-lane5`. It fixes review 2472's
T01, T02, T03 and T05, and record 2510's two "left" items in Qt. Each fix first had a failing test.

- **T01 (ADR 4375).** `Sinks::discard` takes back an output whose writer was dropped. `split`
  calls it for a piece declined after its sink opened. The confined route carries it as
  `SINK_DISCARD`. On main, `files::tests::a_piece_declined_after_its_file_opened_is_not_put_in_place`
  found `out-2.pdf` holding the first 40 bytes of a PDF where it had held "keep". It passes now.
- **T02 (ADR 4376).** The vfs worker refuses an insertion or a replacement whose copied document
  opened only by §C.4's rebuild (`EIO`). `commit.rs`'s premise is corrected. On main, both new
  `a_page_replaced` tests committed. Against the review, a whole document written behind a gap
  opens whole (§7.5.2 NOTE 1), so it is committed. Only a cut-short copy behind a gap is refused.
- **T05 (ADR 4377).** `FileSinks::commit` syncs each staged file before its rename and each
  directory once after. A split into 1 000 files spent 0.22 s of 7–8 s in `fsync`.
- **T03 (ADR 4378).** A panic hook removes the staged files under the list's lock and exits 6.
  `catch_unwind` is gone. Under `panic = "abort"` with the hook call removed, `tests/panics.rs`
  saw no status: the process died by signal. With the hook it passes under both strategies. The
  first run found a piece another thread staged while the hook was removing files, so creating a
  file and listing it is now one step under the lock.
- **Qt (ADR 4379).** `holds_for_the_print` refuses a tab chosen, the next document and a close
  while the print stands, and resyncs the strip. `runThePrintDialogue` takes `Busy` before its
  first host call, and `Busy` restores the value it found. On main, both tests in
  `print_holds_the_tabs.rs` failed: the focus moved to 1, and the guard came after `host_->`.

**Not on the launch or turn path.** Each change runs in a transform run, a face's page write or a
print.

**Gates.** One `-p` set: pdf-transform, pdf-vfs, pdf-fuse, pdf-vfs-ffi, viewer-confined,
viewer-host, viewer-core, viewer-ffi, viewer-qt. fmt 0; clippy `-D warnings --all-targets` 0;
nextest `--lib --bins --tests` under `xvfb-run -a`: 3395 of 3396 passed. The one failure was
`a_write`'s `a_copy_cut_short_is_recovered_and_says_so`, which ADR 4376 reverses. It is now
`a_copy_cut_short_is_refused_by_name`, and pdf-vfs re-ran with 120 passed. The empty manifest is
unchanged. rustdoc `-D warnings --document-private-items` 0 for the three touched crates;
`cd fuzz && cargo check --bins` 0; `cargo test -p conformance` 0.
