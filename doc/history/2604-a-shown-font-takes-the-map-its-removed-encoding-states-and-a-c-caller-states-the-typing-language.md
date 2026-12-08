# 2604 — A shown font takes the map its removed encoding states, and a C caller states the typing language

2026-12-08, worktree `pdf-viewer-lane6` on the unmerged stack of rounds 2597 to 2601. Records
2598's left 2 and 2601's left 1 and 2; ADRs 5037, 5038, 5039.

- **The one-processor sweep (ADR 5037)**: the `engine` suites of pdf-script and pdf-script-worker
  (275) and pdf-model's script, XFA and form tests (588), three runs at eight threads on one
  processor and eight copies at once, all passed — and so did ADR 4998's race planted back. With
  eight busy loops on that processor the plant failed 2 of 2, and so did one unplanted test once in
  four: `end_to_end::a_run_the_engines_budgets_stop_answers_inside_the_deadline` read 516 ms around
  a run whose first included the worker's spawn, which no deadline covers, with no run killed. It
  now asserts the deadline's own verdict (no death, one spawn); planted with a 400 ms wall it fails.
  Two loaded runs of both suites and four of the four clock-sensitive binaries pass.
- **ToUnicode at 2a/2u (ADR 5038)**: no PDF/UA sample reaches it now (ADR 4917; four composite
  fonts remain). The veraPDF corpus at 2a/2u, walked for the first time, had three at 2u, all
  shown fonts: a symbolic Wingdings removed by the glyph proof, and two the `cmap` restatement made
  symbolic. Both routes now write the map the removed encoding states over every shown code, or
  none. Two fixtures in `truetype_cmap.rs`, failing first with the output check's regression.
  Census, nothing authorised: PDF/UA 2a 127, 2u 80 refused, unchanged; veraPDF corpus 2a 2 494
  unchanged, 2u 1 066 → 1 063, none newly refused; veraPDF passes the three and both fixtures.
- **The C preferences (ADR 5039)**: the `PREFERENCES` record carries the typing language as a third
  line; `quorra_window_preferences_typing` answers all three; counts 456 and 434, ABI version 2;
  header, C# interop and the Windows dialogue; `preferences_tests` and the C program.
- **Ledger**: 9.10.2 and 9.10.3 `implemented`, unchanged.
- **Left, in order**: (1) a shown code whose name resolves to nothing keeps the refusal (none in
  the corpora); (2) Q2096 and record 2589's left items.

**Gates.** fmt 0 (second run); clippy `-D warnings --all-targets` 0 over pdf-script,
pdf-script-worker, pdf-model, pdf-archive, pdf-transform, pdf-vfs, viewer-ffi, viewer-host (the
first run: two functions past 100 lines, split); clippy with `engine` 0; `platform-check --lint` 0;
the three bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` over the eight 6329 of
6329, the manifest expecting none; with `engine` 275 of 275; rustdoc private of pdf-transform,
viewer-ffi and pdf-script-worker 0; no public type changed, so no fuzz; conformance 0 after `git add -N`.
