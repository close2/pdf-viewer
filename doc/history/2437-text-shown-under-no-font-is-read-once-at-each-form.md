# 2437 — Text shown under no font is read once at each form

Round 2437, in the worktree `pdf-viewer-lane3`, on main at `2bac6b7a3`. It took round 2433's slow
`page` fuzz unit, `a6689d88`. ADR 4183; Q1560 unused.

- **The cause.** The brief read the file as a page filling with the pattern `/P0`. Recovery reads it
  otherwise: each object number resolves to its last definition. So the page draws `/F Do /G Do`, and
  `/G` is a Flate stream with no `/Subtype`. `/F` is seventeen levels of `/F Do /F Do`, then one form,
  then twelve more levels ending at an object that does not parse. That one form is the second
  copy's `/F Do` run on into the third copy's header, `1 0 obj << … 2 0 R >> endobj` and `BT /T3 24 Tf
  (AAAA) Tj ET`. `perf` of a release probe (2.1 s) showed the interpreter, the content lexer, state
  clones and `add_clip`. The form was read at each of its 2^17 invocations: `markless.rs` admitted
  neither text nor a stream whose lexing needed a repair (the reference).
- **The fix** (ADR 4183). The scan admits a text object whose shows follow a `Tf` of the form's own
  that sets no font: a name that reaches no `/Font` entry and is none of the fourteen. Table 103 then
  makes every show draw nothing in any state. Such a form is read once a page (ADR 4103). The shows
  it counted are held beside its notes and added at every invocation left unread, so
  `Unsupported::Text` counts what every reading would. A lexing repair, logged at the form's own
  site, becomes a report where only whether a form marks is asked.
- **Tests** in `tests/hostile_budgets.rs`. Two fan-outs, a fontless show at level thirty (count
  exactly 2^30) and the fuzz shape at level twenty-eight (count 2^28, the repair logged once), were
  each killed at 90 s on main. Both pass. The control (a standard-14 name, the invoker's font, a no-font
  `Tf` undone by `Q`, each drawing four times at four invocations) passes on main and here.
- **Left.** ADR 4077's remainder: text under the invoker's font, a painting operator that paints
  nothing, and any operator the scan does not admit.

**Fuzz.** The slow unit took 72 ms through the release fuzz binary (10.4 s before). The ten-minute
run over a copy of 2417's corpus with the unit in it: 0 oom, 0 timeouts, 0 crashes, coverage 9874 to
9896, no artifact and no slow unit.

**Gates.** Over `-p pdf-model`: fmt 0, clippy `-D warnings --all-targets` 0, rustdoc 0, `cargo
build -p pdf-sandbox --bins` 0. Nextest of pdf-model and 27 reverse dependents: 7845 passed, 1
failed against 0 expected — viewer-host's `a_sheet_past_its_budget_is_stopped_from_the_toolkits_thread`,
a 100 ms bound under the suite's load, which passed alone in 2 s. `cargo test -p conformance`:
`repair_census` named the `unwrap_or` on the font a `Q` restores, now a refusal; then 0. On the
final source: fmt 0, clippy 0, rustdoc 0, nextest of pdf-model 0 (3293 passed).

**Launch.** Counted once on the final source: exit 0, 37 figures banded, 0 outside.
