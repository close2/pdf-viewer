# 2532 — The outside promise-jobs pull request lands with its author kept

2026-12-05, worked in the worktree `pdf-viewer-lane5`, on main at `3bcffcf8e`. The owner's
`doc/questions/A1905` accepted outside pull request #4 by option (a): rebase it with its author kept,
renumber its ADRs, gate it on Linux.

- **The two commits, cherry-picked.** `git log --format=%an` names the contributor on both. The
  first merged without a textual conflict. The second conflicted once, in `engine/mod.rs`'s
  constants, where main had since widened `MAX_LOG_CHARACTERS` to cut a thrown value's text (ADR
  4392). `MAX_REJECTIONS` went before it and main's wording was kept. Their ADRs 2865 and 2866 were
  taken on main by signature decisions, so they became 4517 and 4518, with every reference
  renumbered inside its own cherry-pick. Each message ends "Adapted on landing: …". Main's timer
  budget (ADR 4354) and format walk (ADR 4390) live in `pdf-model`'s view state and do not meet the
  job queue. The `JSON.parse` guard (ADR 4391) records an over-deep text as `record.exceeded`, which
  `Realm::run` reads after the jobs, so a guard tripped inside a job still ends the run by name.
- **One defect, test first (ADR 4520).** In the XFA realm an unhandled rejection's reason became
  the run's refusal sentence uncut, at 100 049 characters for `'x'.repeat(100000)`. `jobs::unhandled`
  now cuts it with `thrown`.
- **The flaky clock test, its cause.** Boa 0.22 counts loop iterations per call frame and never
  resets the count inside it, so the test's nested loops share one count of 100 000, and that count
  races the 100 ms clock. With the wall raised to 10 s, a 1 000 × 1 000 nesting ends
  `LoopIterations(100000)` at about 184 ms here, against the contributor's 80 ms. The test now lifts
  `loop_iterations` as it lifts `steps`.
- **The gap inside one job.** A worker test moves the native-callback runaway after an `await`, and
  the deadline kills it and names it, as ADR 4517's Cost says.
- **CI (ADR 4519).** No job built the `engine` feature. `check` now lints the two crates with it and
  `test` runs them with it. Linting with it surfaced eight clippy 1.100 errors in
  `pdf-script-worker`'s own tests (`script_column.rs`, `form_script.rs`), and rustdoc with it one
  broken link in `worker/form.rs`. No gate had compiled any of them, and all are fixed.
- **Habit.** A test that lifts one budget to show another stops a run lifts every budget that
  counts the same work.

**Gates.** Over `pdf-script` and `pdf-script-worker`, with and without `engine`: fmt 0, clippy
`-D warnings --all-targets` 0 and 0, nextest with `engine` 273 of 273. Nextest without it, with
`viewer-host` beside them, was 600 of 600 once `pdf-media-worker` and `pdf-transform`'s workers were
built. Its first try lost 28 `viewer-host` tests to those two missing programs. The audit diff was
failed 0, expected 0. Rustdoc `-D warnings --document-private-items` passed with and without
`engine`, `fuzz` `cargo check --bins` passed, and `cargo test -p conformance` passed 510 of 510.
