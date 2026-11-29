# 2371 — The patched inflater, and an update that numbers past every entry

An audit-fix round in the worktree `pdf-viewer-audit`, on main at `c9e3363b9`. It answers review
2364's D01 and D02 and review 2363's W01 and W02; each test was seen to fail before its fix.

- **D01 (ADR 4019).** `Cargo.lock` and `fuzz/Cargo.lock` move zlib-rs 0.6.6 to 0.6.9 and nothing
  else; flate2 1.1.9 already admits it. `crates/pdf-syntax/tests/flate_drop_soundness.rs` under
  `cargo +nightly miri test` stopped on 0.6.6 with "deallocating while item [Unique …] is strongly
  protected" in `<zlib_rs::stable::Inflate as Drop>::drop`, and passes on 0.6.9. `doc/stack.md`
  records the floor.
- **D02 (ADR 4022).** `tools/dependency-lag.py` lists the document path's packages that lag a
  compatible release, from `cargo tree` and `cargo update --dry-run` against the registry. Its first
  run names aes, flate2, landlock and memmap2 among the rest, and no longer zlib-rs.
- **W01 (ADR 4020).** The update's `/Size` and its cross-reference stream's number come from
  `XrefTable::next_object_number`, not from the trailer's `/Size` alone. The review's file
  (`/Index [0 10]` under `/Size 7`) no longer has its font overwritten.
- **W02 (ADR 4021).** An update of nothing returns the file as it is, after the refusals about the
  file. Trailer entries alone on a table are `UpdateError::TrailerOnly`. `Written::unchanged` and the
  viewer's "there was nothing to save" say so. Two submission tests that expected an empty
  section on an unedited form now expect the form itself.

**Gates.** Over `-p pdf-syntax -p pdf-model -p pdf-transform -p pdf-archive -p viewer-core -p
conformance`: `cargo fmt --check` exit 0; clippy `-D warnings --all-targets` exit 0;
`cargo build -p pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` 6840 of 6841 passed, the
one failure this record's own gate paragraph before it was written, against an empty
`expected-failures-current.json`; `cargo test -p conformance --no-fail-fast` exit 0; rustdoc
`-D warnings --document-private-items` of pdf-syntax, pdf-model and viewer-core exit 0;
`cd fuzz && cargo check --bins` exit 0; Miri on the drop test exit 1 on 0.6.6 and 0 on 0.6.9.
`tools/state.sh --round 2371 launch` exit 101: 37 figures banded, one outside —
`PDF20_AN001-BPC.pdf` `open_anon_mib` 1.004 against 0.500 .. 1.000, one page over a figure the last
five rounds read at 0.99 to 1.00. The open's instructions are unchanged (2178.7 thousand against
2178.5 in round 2362), and zlib-rs 0.6.9 allocates the same window and state sizes as 0.6.6; the
page is not cleared, and the comparison of 0.6.6 and 0.6.9 in one clock hold is left.
