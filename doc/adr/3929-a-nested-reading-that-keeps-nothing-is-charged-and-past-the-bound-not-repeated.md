# 3929 — A nested reading that keeps nothing is charged, and past the bound is not repeated

> **Superseded by ADR 4077 (session 2410)**: the owner's amended `doc/questions/A1135` replaced the bound with forms decided once from their bytes (ADRs 4075, 4076).

Session 2310. Status: **accepted and built**. Code: `pdf-model`'s `content/barren.rs`
(`MAX_BARREN_OPERATIONS`, `BarrenWork`, `Reading`), `content/run.rs` (`Interpreter::run`),
`content/list_budget.rs` (`Kept`, `Interpreter::kept_so_far`), `content/report.rs`
(`Interpretation::barren_operators`), `content/divide.rs` and the checkpoint in `content.rs`;
`examples/barren_work_census.rs`; `fuzz/seed_nested_content.py` (`form_fan_out_barren.pdf`). Tests:
`tests/hostile_budgets.rs` (`a_fan_out_of_forms_that_mark_nothing_is_ended_by_name`,
`a_fan_out_of_forms_that_mark_nothing_inside_the_bound_reports_nothing`), `tests/replacement.rs`.
Review 2307's finding S04. Amends ADR 1809 section 3's row "a run that re-reads nested streams"
and section 4; asked of the owner as `doc/questions/Q1135`.

## Context

What a run keeps is charged to `MAX_LIST_BYTES` (ADRs 1507, 1810), and no count of operators refuses
a page (ADR 1809, the owner's ruling: "As long as it isn't a resource problem (only a time problem)
we should allow it"). Between the two, a nested stream that keeps nothing was bounded by
`MAX_FORM_DEPTH` alone. Forty levels of forms, each `/F Do /F Do` and the last empty, are 2^40 - 1
readings in 7.5 KB of file: no depth bound sees them, because the chain is forty deep, and no memory
bound sees them, because nothing is kept. The test written from the finding ran for 120 s and was
killed without returning. That is not a slow page a person waits out; nothing finishes it.

## Decision

1. **A nested reading that keeps nothing is charged the operators it dispatched.** `Interpreter::run`
   takes `Kept` — the list's commands and clips and each part of the readback, the quantities the
   memory bound charges — before and after every nested reading (form, Type 3 glyph, tiling cell,
   soft-mask group, appearance stream). Equal means it kept nothing, and its operators, its nested
   readings' included, replace whatever those nested readings had charged, so nothing is counted
   twice. What a reading keeps is the memory bound's; what it does not keep is this bound's; the
   page's own stream is bounded by its bytes. The two bounds partition the work.
2. **Past `MAX_BARREN_OPERATIONS` (2^20), a reading already found to keep nothing is skipped**,
   reported once as `LimitReached { limit: "MAX_BARREN_OPERATIONS" }`. The page is not stopped: a
   stream not yet found to keep nothing is still read, so the form after the fan-out in the test is
   drawn, and the fan-out unwinds in about one reading per level. A reading is remembered by the
   stream's identity, whether a §8.11 hiding section was open, and the text rendering mode — the two
   states that make a whole reading keep nothing by design.
3. **`Interpretation::barren_operators` is the figure**, carried across a checkpoint and summed over
   a divided read's pieces like `operators`, and `examples/barren_work_census` prints it.

## The bound, measured

`barren_work_census` over the corpus — every document of `doc/pdf.js/test/pdfs`, `doc/corpora`,
`doc/corpora-own`, `doc/veraPDF-corpus` and the corpus cache, the first eight pages of the
first 5 378 read and the first page of the rest; 74 108 of the 103 320 documents listed were reached inside the round's wall, and 50 144 of those opened and were read — found the largest charge on any page to be
**239 385** operators, on `GHOSTSCRIPT-689704-2.pdf` page 1 (413 307 operators in all: 79 795
shows of a Type 3 font whose every glyph is an inline CCITT image mask; why those readings kept
nothing in the walk was not established, and the figure is taken as it stands). The next is 21 390, and 1 622 pages charged anything. The bound is 4.4 times the largest and 49
times the next; no page read reaches it. The rest of the list is the walk a later round finishes,
with the same command. Past it nothing a page marks is lost except under the cost below.

The fan-out seed reaches the bound in 6.8 s under the `gates` profile on this machine under four
lanes' load (5.3 s for the test under `dev`), about 6.5 µs a reading — a form's `Do`, its graphics
state's clone and its clip, not the bound's comparison. A lower bound would end it sooner and leave
less margin; the margin was taken first.

## Cost

§8.10.1 makes a form's result "subject only to the graphics state at the time it is invoked", and the
key holds two parts of that state. A stream that kept nothing under another part of it — a clip that
left its marks nowhere — and keeps something later is skipped there, on a page whose readings that
kept nothing have already spent the bound, and the report says the bound was reached. A page inside
the bound pays one comparison of eight lengths per nested reading. Measured against main in `turn_path`'s
release binary, built from each tree and run alternately under the clock lock (main, this, main,
this, this): `issue14415.pdf`'s turn 30.49 and 34.37 ms on main, 42.95, 33.27 and 32.48 ms here;
`issue19802.pdf`'s 16.38 and 17.40 on main, 27.12, 17.10 and 16.93 here. The one slow run of each
was the first under load, with its `seventh` and `step` slow too, which read no content stream;
the later runs are inside main's spread, so the check costs nothing the gate can see. The fourth run had `bug1743245.pdf` outside (turn
267.15 ms with the device at 300 MHz for half its readings, `step` 73.72), and the fifth had it inside
at 41.09; that run was 33 of 33 judged and 0 outside.

## Why not stop the page, or count every operator

A count of every operator refused the owner's own drawing at four million (ADR 1809). A bound that
stopped the page at the first excess would lose the marks after the fan-out, which a valid file may
have; skipping only what has already been shown to keep nothing loses nothing it drew, which is the
nearest construction to the owner's ruling that still ends the fan-out.
