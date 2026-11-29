# 4022 — A census of how far the document path lags its compatible releases

Session 2371. Status: **accepted**. Context: review 2364 finding D02; ADR 4019.

## The decision

`tools/dependency-lag.py` prints, for every registry package that `pdf-syntax`, `pdf-model`,
`pdf-font`, `render-cpu` and `pdf-signature` reach by normal edges, the lock's version beside the
newest one `cargo update --dry-run` would take. `--offline` asks this machine's cached index and says so.
It is a census and not a gate: a lag is read against its release notes by a dependency round before
the lock moves, and a gate would fail every round on a release nobody has read.

## Why

`cargo deny` sees advisories, and zlib-rs's fix (ADR 4019) came with none. Nothing else in the tree
noticed that the lock's zlib-rs had not moved since the lexer's first commit.
