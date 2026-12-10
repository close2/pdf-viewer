# 5981 — A worker killed mid-page is killed in a page that never finishes

Session 2722. Status: **accepted**.
Context: ADR 0734 (a breach restarts the worker), ADR 5213 (no other size first), ADR 4077 (the
fan-out that keeps nothing), the composited-pixel bound refused before the draw (`f3d17e5d8`).

## Context

`viewer-gtk`'s `a_worker_killed_mid_page_is_replaced_at_the_readers_view` failed on CI three times
on 2026-12-10 (runs 48451507416, 48486115553, 48526755682), each its two-minute `turn_until`, and
passed in 0.9 s here. Each CI log prints, as the test starts, "the draw would composite at least
68719499712 pixels, past this backend's bound of 68719476736 for one draw": the five-level fan-out
of page-covering fills, at the size GTK gives under CI's display, composites 22 976 pixels past
2^36, and since `f3d17e5d8` (2026-12-09 20:51, before all three runs) that is refused before
anything is drawn. The worker answered at once and was idle; the window's `busy` was stale because
the test slept 300 ms without turning the loop; and a worker killed while idle is noticed only when
the courier next writes to it, which was after the test had given up.

## Decision

Both `viewer-gtk` tests whose premise is a worker inside a page that will not finish —
the breach and `escape_ends_a_busy_worker_without_blocking` — open
`amplification::document_with_leaf(40, 2, "f")`: 2^40 readings of a fill with no path, which keep
nothing and composite nothing, so no memory bound and no composited-pixel bound answers the page at
any size. The breach test kills on the window's own sent-and-unanswered batch, with no sleep.

A worker that dies while idle being found at the next batch is unchanged and intended: it costs the
reader nothing until they ask for something, and then the restart is ADR 0734's.

## Consequences

- No bound was raised. The test cannot fail first here, because this display's size keeps the old
  page under the bound; the three CI logs are the failing evidence.
- A page whose time to finish depends on the window's size is not a premise a test may hold.
