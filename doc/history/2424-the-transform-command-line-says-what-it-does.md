# 2424 — The transform command line says what it does and refuses what it cannot do

Round 2424, in the worktree `pdf-viewer-lane4`, on main at `9bd6d568b`. It closed review 2397's
nine low findings in `quorra-transform`: C09 to C13 and C15 to C18. ADRs 4131 to 4134.

- **C09** (ADR 4131): `FileSinks::commit` keeps the file a name held as a hidden `.kept` link
  before renaming onto it, and a failure takes back every output already placed, last first; the
  error says no output was put in place, or names what could not be given back. What it cannot
  promise (the window before a take-back, a killed run's leftovers) is stated, not swept.
- **C10**: the usage says `ask` puts the question on the terminal and refuses with exit 4 where
  there is none, which is what `ask_before_the_operation` does.
- **C11** (ADR 4132): the colon split is `Arguments::input`, `merge` only, as RFC 0002 section 4.3
  gives it; `render scan:5` opens `scan:5`. The RFC's `--input`/`--range` is recorded unbuilt in
  `doc/todo/57`.
- **C12**: the binary's examples run `quorra-transform`.
- **C13** (ADRs 4132, 4133): `--` ends the options; `-` is refused by name as standard input; a
  valued flag whose next argument is one of the program's flags is refused naming both.
- **C15** (ADR 4134): `pack_files` asks whether a named pack directory is one (read as itself, so
  the confined broker answers it from its fences); only a missing file is the pack's absence.
- **C16** (ADR 4134): `Refusal` and `merge` count inputs from 1 (`input 2`), `Refusal::source`
  gives the index, and the program leads the failure with the path the person wrote.
- **C17** (ADR 4133): a second value for a flag outside `REPEATABLE` is a usage error naming both;
  a second `--font` for one `/BaseFont` too.
- **C18** (ADR 4134): `attachments.rs`'s `undecodable` turns `StreamRefusal` into a sentence
  naming the filter or the entry and the clause.

Each finding had its test fail first: nine tests, three in the binary's sources (run in both
`quorra-transform` and its worker) and six in `tests/verbs.rs`, twelve red runs before the fix. No ledger row moved:
the findings are the command line's, and no clause's implementation changed.

**Gates.** fmt and clippy `-D warnings --all-targets` over `-p pdf-transform` exit 0; `cargo build
-p pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` over `-p pdf-transform -p pdf-vfs -p
viewer-ffi -p viewer-host` 2293 passed, 35 skipped, exit 0, no difference from
`expected-failures-current.json` (empty); rustdoc `-D warnings --document-private-items` exit 0;
`cd fuzz && cargo check --bins` exit 0 (`Refusal::source` is new); `cargo test -p conformance`
exit 0. Launch not owed.
