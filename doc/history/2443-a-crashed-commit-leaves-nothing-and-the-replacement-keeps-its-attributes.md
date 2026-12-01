# 2443 — A crashed commit leaves nothing, and the replacement keeps what the document carried

Round 2443, in the worktree `pdf-viewer-lane5`, on main at `79118e901`. It fixed the three parts of
review 2395 that rounds 2425 and 2430 left in `crates/pdf-vfs`: F06's crash leftover, F07's group,
ACLs and extended attributes, and F17's write in place under a served generation. Each was still
open at HEAD. Each has a test in `crates/pdf-vfs/tests/a_replace.rs`, and with HEAD's sources and
the tests kept all four failed: a killed commit left `.killed.pdf.pdfvfs-<pid>-0`, a planted
leftover stayed, the group came back 1001 where it was 44, and the embedded file was served as
`BBBB` under the key of the document that held `AAAA`. ADRs 4207 to 4209.

- **F06** (ADR 4207): `replace.rs` writes the replacement unnamed (`O_TMPFILE`) on Linux and names
  it (`linkat` through `/proc/self/fd`) only the instant before the rename; elsewhere, or without
  `/proc` or unnamed files, it is named from the start. The next commit of the same document
  sweeps every name of exactly that shape, under the `flock` and after `still_named`.
  `FileBacking::commit` takes the lock too.
- **F07** (ADR 4208): the group (`fchown`), every extended attribute the process can list — the
  access ACL among them — and the mode, last, are carried onto the replacement before a byte is
  written; one that cannot be refuses the commit by name (`CommitError::Unkept`,
  `VfsError::Unkept`, `EPERM`). `rustix` with `fs`, Linux only; no C, `forbid(unsafe_code)` kept.
- **F17** (ADR 4209): `Backing::snapshot` returns a `Snapshot` with a `Witness` — for a file, a
  duplicate of the descriptor the bytes are read through. Every worker question goes through
  `Current::ask`, which asks the witness after the answer; an answer read while the key moved is
  `VfsError::Rewritten` (`ESTALE`), never cached, and the next operation builds the new
  generation. `commit_over` reads the key and the checked bytes from its locked descriptor.
- RFC 0003 section 5.4 and `doc/crate-map.md` say what the three ADRs decided.

Left: Q1532 (replace a page as a core verb) and the FUSE face's `O_TRUNC` onto a page, as round
2430 left them; two files the document names identically are still told apart by place; the
witness cannot see a write in place that keeps the length and the last `startxref` inside one
clock tick (ADR 4209). Review 2395 has no other finding open.

**Gates.** Over `-p pdf-vfs -p pdf-vfs-ffi -p pdf-fuse`: fmt 0, clippy `-D warnings --all-targets`
0, `cargo build -p pdf-sandbox -p pdf-media-worker -p quorra-sound --bins` 0, nextest `--lib --bins
--tests` under `xvfb-run -a` 0 (156 passed, 2 skipped, nothing against
`expected-failures-current.json`); rustdoc `-D warnings --document-private-items` for `pdf-vfs` 0
once a public comment stopped linking the private `replace::sweep`; `cd fuzz && cargo check --bins`
0; `cargo test -p conformance` 0 once the test file's header stopped naming rounds (ADR 1023's
`round_numbers` gate).
