# 2599 — A count is not raced by a clock, a C caller asks for the raster, and a page past the budget prints in bands

2026-12-07, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2587 to 2596.
RFC 0017 sections 3.8, 4.1 and 4.2; XFA 3.3 page 380; ADRs 2525, 3469, 4903, 4975.

- **The flaky test (ADR 4998)**: `a_script_that_puts_too_many_questions_is_ended_with_a_sentence`
  runs ten thousand questions under the activation's one-second sequence clock; past the second the
  clock refuses the activation's next run and the report names the clock, not the questions. Eight
  copies on one processor failed eight of eight at line 349; held off the clock
  (`hold_sequences_to`, a minute), eight of eight pass, and a host check raised to three times
  `MAX_QUESTIONS` still fails it. The engine suites on one processor found three more counts raced
  by `FIELD_EVENT`'s 100 ms wall (`xfa_javascript`'s containers test, `util_members`' stream test,
  `fixtures`' deep JSON), each now given a minute; the fourth, `end_to_end`'s
  `what_the_budgets_admit_runs…`, runs in the worker under its fixed `FIELD_EVENT`, which no test
  can move: left.
- **The C ABI (ADR 4997)**: `quorra_print_job_set_raster` and `quorra_print_job_set_no_fallback`,
  each a `bool`; both together stop at prepare with status 2. Entry points 455, signatures 437,
  `QUORRA_ABI_VERSION` stays 2. Header, C# interop, `print_a_job.c` and its test.
- **Bands (ADR 4999)**: `xps::Options::band_pixels` (print-windows: `viewer_core::MAX_PIXELS`);
  a region past it is drawn as full-width bands of `budget / width` rows, each
  `rasterize_window` of the page's own grid, placed on whole pixels. `Fallback::bands` in both
  reports. A page whose target the core refused for `TargetTooLarge` gets it unbounded in pixels
  from `print-windows`, and `PrintPage::will_not_print`'s sentence is replaced by one naming the
  bands. Plants: a band one row short fails check 3; no banding fails the count; `in_bands` off
  fails the poster test with the old status 5.
- **Ledger**: 12.2 stays `departed`; no clause names a band or a test's clock.
- **Left**: `end_to_end`'s worker budget under load (a test-only wall budget for the worker needs a
  protocol decision); an activation stopped by the clock drops the sentence its finished script
  ended with (`pdf-model`'s report); `--route gdi|ipp|raw`.

**Gates.** fmt 0 and clippy `-D warnings --all-targets` 0 over pdf-script, pdf-script-worker,
print-job, print-windows, viewer-core and viewer-ffi (third run: `unused_qualifications`,
`arithmetic_side_effects`, then a `let…else`); clippy of the two script crates with `engine` 0;
`tools/platform-check.sh --lint x86_64-pc-windows-gnu` 0; msvc clippy of print-job and print-windows
0; pdf-sandbox, pdf-media-worker and pdf-transform bins 0; nextest `--lib --bins --tests -j 8` under
`xvfb-run -a` over those six and viewer-host, viewer-confined, viewer-gtk, viewer-qt and viewer-ui
2230 of 2230, the manifest expecting none; with `engine` 273 of 273, eight times at load 44 and
six on two processors; on one processor all but the worker's left test; rustdoc 0; `fuzz` 0;
`cargo test -p conformance` 0 at the second run (the first read this paragraph's placeholder).
