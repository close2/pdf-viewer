# 4519 — The script engine is linted and tested in CI with its feature on

Session 2532. Status: **accepted**. Context: RFC 0008 section 5.4 (`pdf-script`'s `engine` feature is
off by default, so the host's half links no engine); ADR 4517 and ADR 4518 (outside pull request #4,
whose description named the gap); principle 1 ("Warnings are errors in CI").

`ci.yml`'s `check` job runs `cargo clippy --workspace --all-targets` and its `test` job `cargo test
--workspace`. No workspace member turns on `pdf-script/engine` or `pdf-script-worker/engine`, so
Cargo's feature unification never compiles the engine, the worker program or the tests gated on
`#![cfg(feature = "engine")]` — among them every test of the realm, the job queue and the worker's
deadline. CI's only contact with that code was the fuzz job's build of the `script` targets, which
runs none of it. A green CI said nothing about the engine's behaviour.

**Decision.** `check` gains `cargo clippy -p pdf-script -p pdf-script-worker --all-targets
--features engine`, under the workflow's `RUSTFLAGS: -D warnings`; `test` gains `cargo test -p
pdf-script -p pdf-script-worker --features engine`. The `#[ignore]`d census walks stay ignored: they
need the corpus, which CI does not hold.

**Cost.** One more compilation of the two crates and `boa_engine` in each job, and the worker's
deadline tests' seconds in `test`. The worker's end-to-end tests spawn the confined worker program,
so a runner whose kernel refuses the confinement shows as a red `test`, which is the signal wanted.
