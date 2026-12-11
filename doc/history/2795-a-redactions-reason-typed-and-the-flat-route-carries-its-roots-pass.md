# 2795 — A redaction's reason typed, and the flat route carries its root's pass

2026-12-11, `pdf-viewer-lane6`, branch `round-2795` (cec1a3f48). The audit lane: review 2315's E14
remainder and E17, each re-verified first.

- **2315-E14, the rest** (ADR 6565, Q2296), **premise held, half landed**. `xfa::redacted`'s
  `Redacted::Whole` carries `Unclearable`, seventeen variants, each sentence kept byte for byte, four
  carrying their source error whole; `pdf-transform`'s `Reach::Whole` keeps the variant until
  `whole_detail` says it. Failing first: the redaction tests, rewritten to compare variants, did not
  compile. `Step::path`, `Form::resolve`, `Form::set`, `FormAnswers` and `event.rs` were typed as well
  (`PathError`, `EventError`, `FormError`; a test of their variants failed first and then
  passed) and **do not land**, nor does `Ran::outcome`: the owner's audit test `document_trigger_timing_residual_audit.rs`
  composes the three calls through `String` into `Ran::outcome`, the round rules forbid editing it,
  and no typed design keeps it compiling. Q2296 asks whether a compile-only adaptation may be made; the
  built change is kept outside the tree for the round that lands it.
- **2315-E17, `compose/`** (ADR 6566), **premise held**. `run_ops`'s `unreachable!` is gone: `RunOp::of`
  answers `None` for a child's composite, the plan loop builds its run from it, and `Route::Flat` holds
  the root's pass, made by `Executor::flat_root` only where every root op unboxes. Failing first:
  its test (ADR 6566) did not compile against `run_ops`'s `Vec`. `device/record.rs` was touched too.
- Teaching: the page walk's Stage 6 re-read whole, `raster-gpu/src/compose.rs` having changed; it
  names no route or run, so nothing in it was false; stamped.

No owner audit file edited. No ledger row moved (no clause's reading changed);
`expected-failures-current.json` unchanged, its list empty.

**Gates.** `final.sh` (`-p pdf-model -p pdf-transform -p raster-gpu -p pdf-archive-convert -p
render-raster`, with `audit-diff`, `pdf-model`'s `corpus`, `raster_golden` and `drawn_while_read` at the
gates profile, and `fuzz`), one run on the final source, its stamps equal: fmt, clippy, bins, windows 0;
nextest 0 (6190 passed, 66 skipped; failed 0, expected 0); audit-diff, doc, `corpus`, `raster_golden`
and fuzz 0; `drawn_while_read` 101 at a load average near 70 (`bug1771477.pdf` read in pieces), 0 rerun
alone on the same source; conf 100 on this record's placeholder and the stamp Stage 6 owed, and
conformance rerun whole after both changed.

**Left, in order.** (1) Q2296's answer, then E14's form-question family from the kept change: the
audit test adapted, `viewer-confined`'s form wire carrying `FormError` typed and `AskedForm`'s own
failures as `FormError::Unasked`, `pdf-script-worker`'s client and `viewer-core`'s `script_form` test
turning the error into the script's sentence. (2) E17's rest: `encode/function.rs:135` and
`encode/rare.rs:386` (carry the paint's payload in), `winding/passes.rs:75`, and `viewer-ui`'s
`window.rs` join `.expect`. (3) Q067's E15 and E16. (4) `Backing::commit_over` answering the key it
wrote (ADR 6509). (5) Round 2788's candidate: `current_in` rebuilds a dead worker as `Provenance::Foreign`.
