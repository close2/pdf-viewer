# 2402 — The transform command keeps its inputs and says how it ended

Round 2402, in the worktree `pdf-viewer-lane4`, on main at `035fe3bd3`. It fixed review 2397's C01
to C08 and C14 under the owner's A1413 and A1412, and review 2394's U05. Each finding has a test
that was seen to fail before the fix and passes after it. ADRs 4047 to 4049.

- **C01, C02** (ADR 4047): `quorra-transform`'s file sinks hold a `Guard`, built in the broker
  from the command line. An output that is an input (by device and inode) is a usage error unless
  `--replace-input` is given. A name the document chose (`%t`, `%l`, `-o dir/`) never replaces a
  file: it is refused when taken and put in place with `link(2)`. `attachments` refuses that one
  file and saves the rest. A sink's `AlreadyExists` is 4 and its `InvalidInput` is 1.
- **C08, C14, C03** (ADR 4048): `Exit::Partial` (5) and `Exit::CouldNotRun` (6). Route failures,
  `Refusal::Threads`, a tool that cannot be attempted, the pass bound and a panic are 6. A partial
  redaction is 5, and its test changed from 4.
- **C04, C05, C06, C07** (ADR 4048): `args_os`, with a non-Unicode argument a usage error. A
  per-verb option table, which found `--info` missing from `KNOWN`. The conversion report goes to
  stderr under `-o -`, and `--list -o -` is refused. JSON is written on the failure path.
- **RFC 0002** sections 4.3, 4.4 and 4.5 say what is now.
- **U05** (ADR 4049): `tools/drive-windows.sh` pins lavapipe by both halves, and refuses to start
  without its driver file. `conformance` `drive_pins` holds the pin.

Left: review 2397's C09 to C13 and C15 to C18, in its order. `tools/zoom-probe-drive.py
--headless` is U05's shape and is not pinned.

**Gates.** Over `-p pdf-transform -p conformance -p pdf-vfs -p viewer-host -p viewer-ffi`: fmt
exit 0. Clippy `-D warnings --all-targets` exit 0, after two test-only lint fixes. `cargo build -p
pdf-sandbox --bins` exit 0. Nextest `--lib --bins --tests` under `xvfb-run -a`: 2731 of 2732 on
the first run; the failure was this round's new test, an exit-3 merge. The re-run of
`pdf-transform` and `conformance` passed 2040, exit 0. That matches the empty
`expected-failures-current.json`. Rustdoc `-D warnings --document-private-items` of `pdf-transform`
and `conformance` exit 0. `cd fuzz && cargo check --bins` exit 0. `cargo test -p conformance
--no-fail-fast` exit 0, 487 passed.
