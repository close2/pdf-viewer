# Habits by kind of round — read only the section your kind names (`grep -n '^## <kind>'`)

## code (any round that edits a crate)
- Trap 10: `cargo build -p pdf-sandbox --bins` before nextest of `pdf-model`; `-p viewer-confined --bins` before `viewer-gtk`'s confined tests; `-p pdf-script-worker --bins` before script tests.
- In rustdoc, a bracketed letter in a verbatim quote (`"[a]fter"`) is an intra-doc link: escape it `\[a]` (1944).
- A public type or signature change owes `cd fuzz && cargo check --bins`.
- Rustdoc `-D warnings --document-private-items` of each touched crate in a private target directory (2004).
- A compiler crash with incremental on is a trap, with the compiler version (2048).
- Before adding a question, check whether the action already has a restriction-level path (1983).

## host / loop (viewer crates)
- Nextest of every touched viewer crate including `viewer-ffi`'s C-program tests (let them finish), `viewer-gtk`
  under `xvfb-run -a`; `pdf-script`'s `script_corpus` only if the change reaches a script — say whether it does (1997).

## clause / docs
- When a brief says a trigger is unlit, grep `doc/questions/A*` for a later answer that cites it (1991).
- Check a brief's "every route" against `doc/reviews/1983-specification-audit/features.json` before the first edit (2041).

## measure / pixels / instruments
- A counted floor that falls is read against a release build of the commit that last held the band, diffing callgrind profiles by function.
- Never plant into source a queued walk will build; stop the walk, plant, reverse, restart (1990).
- `tools/bounded.sh --self-test` can fail under load ("one sample cost N ms"): re-run it alone before reading it as yours.
- A full workspace build under a new compiler is ~100 GiB of build directory: `quota -s` first.

## archive / writer
- Every archive fixture output goes through veraPDF even when our own validator says it conforms (2045).
