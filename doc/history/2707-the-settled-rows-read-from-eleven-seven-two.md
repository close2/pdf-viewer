# 2707 — The settled rows read again from §11.7.2, and every flagged quotation made verbatim or attributed

2026-12-10, `pdf-viewer-lane7` on branch `round-2707` (01dd45c78, `main`).
**The program's findings** (`cargo run -q -p conformance --bin verbatim`, ADR 5837). Before: 3187
quotations, 2964 verbatim, 38 `case`, 3 diverging, 182 absent. Every `case` was a first letter
whose case the writer changed with no bracket; each is bracketed now (ADR 5861), in double, single
and curly quotation marks alike. The three `diverges`: §7.6.2 quoted `[Table 26]` for the table's
title, now its words; §9.8.3.3 quoted Issue #5's inserted words as the standard's, now in italics
as the erratum prints them; §12.8.3.4.8 closed a NOTE at a period the standard does not print
there. The 182 `absent` were classified (a Sonnet helper, checked here): 74 edited — an
own phrase out of quotation marks, a source named (an erratum, an RFC, a program's message), a
quotation spliced to the standard's words; five that would substitute another sentence are held.
After: 3165 quotations, 3030 verbatim, 0 `case`, 0 diverging, 135 absent, almost all attributed.

**The order.** `reading_order -- 7 8 9 11` from §11.7.2 to §9.6.5.4, every backticked name checked
against `crates/` and `tools/` by script, corpus counts and other renderers' figures out (ADR 5861).
- **§11.7.2**: named `Unsupported::BlackGeneration` as live after ADR 2549 implemented §11.7.5.3
  (the variant is gone); §8.6.5.9's "shall be treated as OFF" called *forbidding* a pair, here and
  in two more rows, where it folds one into another; four corpus counts out. New test
  `a_page_group_naming_four_unprofiled_components_is_refused_by_name`: a page group `/CS` of a
  four-ink `DeviceN` is refused by `press_for_entry`'s own sentence; planting that arm's `4` as `5`
  failed it (the message became the generic "not four this tree can sample"); reverted.
- **§7.10.5.2**: `ordering_reaches_a_boolean` is `provable_error`; two census paragraphs made commands.
- **§11.6.4.3**: `Interpreter::alpha_sources` and `alpha_sources_mark` are `Interpreter::readings`.
- **§8.7.4.4, §8.7.4.5.7, §11.5.3, §11.7.5.3, §7.2.2, §7.7.3.2, §7.9.4, §7.11.3, §8.5.3.2, §8.9.5.1,
  §8.9.7, §9.2.4, §9.6.2.1, §9.7.6.1, §9.8.1, §9.8.2, §11.7.4.4, §7.5.6**: corpus counts, other
  renderers' figures and "since ADR" history out; claims read true.
- Read, no change: §8.7.4.5.8, §7.9.7, §7.3.2, §7.6.x, §7.10.5.3, §7.5.x, §7.4.4.x, §11.4.7, §9.4.3.

**Gates.** `final.sh` over `conformance` and `pdf-model`, with `platform-check --lint` added (pdf-model
is windows-checked). First run: fmt 0, clippy 101 and windows 101 (`doc_markdown` on the new test's
`DeviceN`; fixed), bins 0, nextest 100 (3978 run, one failed: this record's Gates paragraph;
`audit-diff.py`: failed 1, expected 0), doc 0, conf 100 (the same test, and `hostile_shapes`'s
50 ms spin bound under four lanes' load). The final run's statuses are the report's.

**Left, in order.** (1) Corpus counts and other renderers' figures still in §7.4.6, §7.4.4.1,
§8.4.3.2, §9.5, §11.6.4.3, §11.6.5.1 and §11.6.6. (2)
`reading_order -- 7 8 9 11` from §9.6.5.4's successor (row 136). (3) The five held `absent`
(§7.5.5, §9.6.4, §9.10.2, §10.7.4, §14.7.1: a quotation no clause holds) and §9.4.3's operator `"`
that opens false spans; the rest are attributed, which the program cannot read (ADR 5861).
