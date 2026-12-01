# 2435 — An annotation's author is the reader's to give, a colliding import is refused, and a read-only press is asked

A clause round on main at `40f1130af`, in the worktree `pdf-viewer-lane4`. It built three owner
answers that no round had: A1346, A1347 and A1376, each confirmed unbuilt at HEAD and each given a
failing test first. ADRs 4175 to 4177 record them; ADR 4178 and Q1552 are unused.

- **A1346, option 1 (ADR 4175).** Table 172's `/T` is a host preference, empty by default.
  `ViewState::set_annotation_author` (empty is none) and `save` writes `/T` on what the reader
  added, never on an imported comment (`Added::imported`). `Command::Author` carries it, crossing
  the confinement as kind 60; `--annotation-author <name>` is a reader word in `ReaderWords`, so
  every window and the C ABI's settings take it, and the C ABI adds
  `QUORRA_READER_ANNOTATION_AUTHOR` (8) and `quorra_annotation_author`, with the C# interop. A
  trace says whether a name was stated and never prints it. It is not in `policy::Settings`, which
  round 2434 was changing. Red: `annotation_author.rs` did not compile at HEAD.
- **A1347, option 3 (ADR 4176).** An FDF or XFDF comment whose `/NM` the page already holds — in
  the file, added earlier, or earlier in the same import — is refused by name in
  `Imported::refused` (Table 166). Option 1, replacement, waits for review 2379's N05; the comment
  at the refusal names ADR 4176. Red: with the check switched off the test placed three of three.
- **A1376, option 2 (ADR 4177).** A press on a read-only non-widget annotation asks at `ask`
  (`Held::Press`; a `yes` releases the click where it was aimed) and warns at `warn`; widgets keep
  ADR 4007's one question on the fill. Red: the link turned the page at `warn` with no warning.

Ledger: no status moved (12.5.2 `departed`, 12.5.3, 12.5.6.2 and 12.7.8.3.4 `implemented`); the
new tests are named on 12.5.3, 12.5.6.2 and 12.7.8.3.4.

**Gates.** Over `-p pdf-model -p viewer-core -p viewer-confined -p viewer-host -p viewer-ui -p
viewer-ffi -p viewer-gtk -p viewer-qt`: fmt 0 and clippy `-D warnings --all-targets` 0;
`pdf-sandbox --bins` 0; nextest `--lib --bins --tests` under `xvfb-run -a` 100 on the first pass
(5069 run, 4 failed: the C ABI's stated entry-point counts and the C# interop behind the new call)
and 100 on the second (1 failed, the stated count of `unsafe` signatures), each brought level and
the test run again, against an empty `expected-failures-current.json`; rustdoc `-D warnings
--document-private-items` 0 for each crate; `fuzz` `cargo check --bins` 0; `cargo test -p
conformance` 101 on a quotation with no clause before it, then 0 once cited. The counted launch
(`tools/state.sh --round 2435 launch`, `pdf-model` having changed) 0: every counted figure inside its
band, the clock figures unjudged at a load average of 28.

Left: a preferences dialogue for the name in the toolkit windows (a word on the command line
today); A1347's in-place replacement after N05.
