# 2451 — A replacement is walked and fuzzed, and a name past the end says what it means

Round 2451, in the worktree `pdf-viewer-lane4`, on main at `23cfc2213`. It took the three things
record 2449 left after A1532's `Write::ReplacePage`. ADRs 4239 to 4241; ADR 4231 gains a pointer.

- **Walked and fuzzed** (ADR 4239): `write_corpus.rs` has a sixth verb, a copy onto `pages/0001.pdf`
  through `create_replacing`, held to the other verbs' claims and to one update — the appended bytes
  name one `startxref`, a new column `not_one_update`. `vfs_write` takes the verb modulo seven; a
  committed replacement is one backing commit and leaves the listing's pages less one plus the
  copy's. The seeder frames a seventh way; `doc/verify.md`, `tools/state.sh`, `doc/todo/02` say six.
  The walk's first run aborted on a stack overflow that `gdb` placed outside every verb: its
  documents were a `par_iter`, and a pool thread waiting in `draw` ran the next document on top of
  itself, seventy deep (ADR 3941's hazard). They now run on `own_threads::map`, as `read_corpus`'s do.
- **A name past the end** (ADR 4240): `Vfs::create` did not read A1404's binding, so after
  `rm pages/0006.pdf` the same name appended a page it then could not read, a tombstone before the
  end was a positional insertion, and after `rm pages/0002.pdf` no name appended at all.
  `Vfs::locate_for_create` reads a page name in the listing's names: bound is positional, a
  tombstone is `ENOENT`, the name after the binding's last appends and answers to its page, a name
  further out is `ENOENT`. `consult` and `create_replacing` read it the same way. RFC 0003 section
  5.2's binding paragraph says so.
- **The C ABI's overwrite question** (ADR 4241): `quorra_vfs_overwrite_meaning` answers what
  `quorra_vfs_create` with `replace` would stage — the one call that says `MEANS_REPLACE_PAGE` —
  through `Mount::overwrite_meaning` and `Vfs::overwrite_meaning`, which share the create's decision.
  `quorra_vfs_write_meaning` is unchanged; the header, the two entry-point counts (47) and the C
  program follow.

**Failing tests first.** `a_identity.rs`'s two, `pdf-fuse`'s `a_deleted_name_past_the_end_…` and
the C program's `create a deleted name: ENOENT` line all failed on the unchanged core (the deleted
last page's name staged an append; the next name was `ENOENT`); all pass after.

**Gates.** Over `-p pdf-vfs -p pdf-fuse -p pdf-vfs-ffi` (`pdf-vfs`'s only reverse dependents):
fmt 0, clippy `-D warnings --all-targets` 0, the four crates' `--bins` build 0, nextest `--lib --bins
--tests` under `xvfb-run -a` 0 (167 passed, 2 skipped; nothing against
`expected-failures-current.json`), rustdoc 0, `cd fuzz && cargo check --bins` 0 and clippy of
`vfs_write` 0. `vfs_write` under `tools/fuzz.sh`
(4678 seeds from `fuzz/seed_vfs_write.py`, `doc/verify.md`'s line): 601 s, 119 541 runs, no crasher, 3204
edges past the seeds. `write_corpus` under the lock: 974 documents, replace committed 936 and refused
32 by name (scan-rebuilt tables), every failure column 0, exit 0. `cargo test -p conformance` 0.

Left: the KIO worker (`kio/`) does not yet ask `quorra_vfs_overwrite_meaning` to word its question.
