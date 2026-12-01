# 2430 — The KIO face tells Dolphin what changed and refuses what it cannot hold

Round 2430, in the worktree `pdf-viewer-lane4`, on main at `d2b5866ca`. It fixed review 2395's
F08, F09, F14 and F15, the four findings left in the KIO face (`kio/src/pdfworker.cpp`); each was
open at HEAD. The tests are the KIO harness (`kio/test/drive_the_worker.cpp`, driven by
`crates/pdf-vfs-ffi/tests/the_kio_worker.rs`) and the C program (`crates/pdf-vfs-ffi/c/`). With
F14's half of the harness in place and the face unchanged it printed `listed 555 statted 555`;
the other three read off HEAD's `put` and `del`. ADRs 4155 to 4158; Q1532.

- **F15** (ADR 4155): `quorra_vfs_create` takes KIO's `Overwrite` as `replace`; an existing name
  is `EEXIST` without it, and with it a page or a filed attachment is refused by name (`EPERM`),
  `meta/info.json` replaced. Existence is a `stat`, not a listing of `pages/` (A1404).
- **F09** (ADR 4156): the core's staged transaction crosses the C ABI (`create`, `write_at`,
  `flush`, `release`); `put` writes each block as it arrives, and 600 MiB offered is refused
  after 513 with `EFBIG`. `InFlightFull` is now `ENOSPC` (`Errno::NoSpace`, 14 kinds); `pdf-fuse`
  maps it, and KIO keeps its sentence.
- **F14** (ADR 4157): `entryFor` builds listing and stat entries alike, with
  `quorra_vfs_writable` (a directory is writable where a name in it is) and the document's time,
  owner and group.
- **F08** (ADR 4158): after each commit the face emits `FilesRemoved` and `FilesAdded` over
  `quorra_vfs_directories`, taken before and after; the harness runs under `dbus-run-session`.
- RFC 0003 sections 5.2 and 5.4 say what ADRs 4155 and 4158 decided.

Left: Q1532 (replace a page as a core verb); the FUSE face's `O_TRUNC` onto a page; F06's crash
leftover, F07's group, ACLs and extended attributes; F17's in-place rewrite under a served
generation.

**Gates.** Over `-p pdf-vfs -p pdf-vfs-ffi -p pdf-fuse` (their only reverse dependents are each
other): fmt 0, clippy `-D warnings --all-targets` 0, `cargo build -p pdf-sandbox --bins` 0,
nextest `--lib --bins --tests` under `xvfb-run -a` 0 (151 passed, 2 skipped, the KIO and C
tests run), nothing against `expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` 0 for each; `cd fuzz && cargo check --bins` 0 (`Errno` gained a
variant); `cargo test -p conformance --no-fail-fast` 0; the KIO face's CMake build warns nothing.
