# 2539 — The C library converts in the worker, an encrypted document converts with its password, and a lookup keeps the request's deadline

2026-12-05, worked in the worktree `pdf-viewer-lane3`, on main at `4cdab2f58`. The leftovers of
rounds 2521 and 2522, in their order. Tests were written before each change; those of items 1, 2
and 4 could not compile against the old code (`convert_and_wait`, `Unresolved::Expired` and the
window's lent password did not exist), and item 3's two window tests drive behaviour 2522 built.

- ADR 4553: `quorra_archive` (and `quorra_answer` where it releases the grant) converts through
  `Converter::convert_and_wait` in `quorra-transform-worker`, waited for on the calling thread;
  the JSON report comes from the worker's `--report=json`, for which `quorra-transform` now writes
  the conversion's human report to standard error under `--report=json` too. A missing worker
  converts nothing and says so. `QUORRA_ABI_VERSION` stays 2 (its rule is the by-value structs).
  The C test program is given the worker and checks the file and the JSON came back.
- ADR 4554: the confined window keeps the card's password beside the path it opened and lends it
  only to that file's conversion; it reaches the worker on descriptor 3 as every window's does.
- ADR 4555: Shift+A end to end in the C library's window (`window::archive_tests`) and in
  `quorra`'s headless driver, the converted file read back and opened.
- ADR 4556: `reach::resolve` runs the lookup on a thread and waits at most the time `TIMEOUT`
  leaves; the agent gets the remainder. An expired lookup is `TransmitError::Unresolved` saying
  the resolver gave no answer within the request's ceiling and nothing was sent. A literal asks no
  resolver. The seam is `Arc<reach::Lookup>`.
- Tests: `archiving::runner::tests` (the waited conversion in the worker with file, lines and JSON;
  no worker; an encrypted document under its password, the password said nowhere),
  `reach::tests` (a ten-minute resolver expires at 200 ms; a literal), the confined window's lent
  password, and the two window tests.
- Left: nothing of the four. ADR 4436's consequence on the lookup is superseded by ADR 4556.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over viewer-host, viewer-ffi, viewer-confined,
viewer-ui, viewer-gtk, viewer-qt and pdf-transform 0, its first run having failed on two bindings
too alike in the new runner tests; `tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0;
nextest of the seven `--lib --bins --tests` under `xvfb-run -a` 2713 passed and 55 failed, every
one a media test finding no `pdf-media-worker` or `quorra-sound` built, and all 55 passed once
both were built (the manifest expects no failure); rustdoc `-D warnings --document-private-items`
of viewer-host, viewer-ffi, viewer-ui and pdf-transform 0 after one public link to a private item
was reworded; `fuzz` `cargo check --bins` 0; `cargo test -p conformance --no-fail-fast` 0 after
`git add -N`, its first run having failed on this record's missing gates paragraph.
