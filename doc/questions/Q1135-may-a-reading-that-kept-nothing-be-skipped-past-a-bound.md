# Q1135 — May a nested reading that kept nothing be skipped once such readings pass a bound?

Asked by round 2310. This blocks nothing: ADR 3929 is built, and an answer of no is one constant and
one branch to remove.

## The situation

Your ruling in ADR 1809 (2026-10-10): "As long as it isn't a resource problem (only a time problem)
we should allow it". So no count of operators refuses a page, and a run that re-reads streams which
keep nothing was left to the person's stop.

Review 2307's finding S04 is the case that ruling did not foresee: forty levels of forms, each
`/F Do /F Do`, the last empty — 2^40 readings in 7.5 KB, which no depth bound and no memory bound
sees, because the chain is forty deep and nothing is kept. Nothing finishes it: it holds the
interpreting thread until the person stops it.

## What round 2310 built (ADR 3929)

The operators of a nested reading that kept nothing — nothing added to the display list or the
readback — are counted. Past 2^20 of them, a stream already found to keep nothing (under the same
hiding state and text rendering mode) is **skipped rather than read again**, reported once by name.
The page is not stopped, and a stream not yet seen is still read, so what the page draws after the
fan-out is drawn. The largest figure any corpus page reaches is 239 385; the next is 21 390.

The one loss: §8.10.1 makes a form's result depend on the graphics state it is invoked in, so a
stream that kept nothing under one clip and would mark under another is skipped there — only on a
page past the bound, and said in the report.

## The question

1. **Keep ADR 3929** (recommended): it loses nothing a page drew, short of the stated case, and ends
   the fan-out in seconds.
2. **Remove it**, and leave such a page to the person's stop as ADR 1809 section 4 says.
