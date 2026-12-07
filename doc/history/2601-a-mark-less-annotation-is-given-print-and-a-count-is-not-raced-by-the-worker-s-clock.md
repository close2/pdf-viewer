# 2601 — A mark-less annotation is given Print, and a count is not raced by the worker's clock

2026-12-07, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2591 to 2599.
`doc/questions/A2079`; ISO 19005-2/-4 section 6.3.2; ISO 32000-2 Tables 166–168; XFA 3.3 pages
379–380; ADRs 4853, 4998, 5013, 5014, 5015.

- **A2079 (ADR 5013)**: where every flagless annotation marks nothing (ADR 4853's reading), the
  flags row is `Mechanical(AnnotationFlags)` in `answer_of`, and `decided_by_the_file` asks it
  before any configured answer — a profile answers refusals, and `no-data-loss`'s `try` would have
  removed the links. The report keeps ADR 4853's sentence beside the mechanical decision. Profiles'
  comments and `doc/pdf-a-mitigations.md` restated. The test (three shapes at 2b and 4 under
  `refuse-any-loss`, `no-data-loss` keeping the link, a marking link alone and beside a mark-less one
  still asked) failed first with `Unauthorised`.
- **Newly admitted** (no profile, a Sonnet census): PDF/UA samples 25 at 2b, 25 at 2u, 25 at 2a, 27
  at 4; veraPDF corpus 24 at 2b, 25 at 4 — 151, veraPDF passing all 151. 36 more pairs take the
  mechanical row and stay refused on another row.
- **The worker's wall (ADR 5014)**: `Run::wall` on the wire (`VERSION` 2), `ScriptWorker::with_wall`,
  default `FIELD_EVENT`'s 100 ms; the realm is built under the first run's wall and a run stating
  another is refused. `what_the_budgets_admit…` failed 3 of 3 under `taskset -c 7` at its buffer;
  held off both clocks it passes, and planted with the iteration limit lifted it fails (the worker
  aborts on 384 MiB). One processor also caught `an_expression_past_the_depth_budget…` at the
  250 ms deadline once in three; held off the same way. A new test ends a loop by a stated 1 ms wall.
- **The dropped sentence (ADR 5015)**: the clock stopped the activation inside `discover`, whose
  runs on a scratch copy leave each script's sentence to the cascade that never ran. `discover` now
  says them where a limit ended the activation. `form_script`'s test failed first.
- **Ledger**: 12.5.2 `departed`, 12.5.3 and 12.5.4 `implemented`, unchanged.
- **Left, in order**: (1) record 2581's `fonts/to-unicode-present` at 2a/2u; (2) the other
  in-process tests of a count under `FIELD_EVENT` not yet run on one processor.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-archive, pdf-model, pdf-script,
pdf-script-worker and pdf-transform (second run: an `#[expect]` left on the new helper); clippy of
the two script crates with `engine` 0; `platform-check --lint` 0; pdf-sandbox, pdf-media-worker and
pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` over those five and
pdf-vfs, viewer-ffi, viewer-host 6323 of 6323, the manifest expecting none; with `engine` 275 of
275, and 275 of 275 under `taskset -c 7`; rustdoc 0; `fuzz` 0; `cargo test -p conformance` 0 at
the second run (the first read this paragraph's placeholder); veraPDF 151 of 151 census outputs and the six fixture outputs.
