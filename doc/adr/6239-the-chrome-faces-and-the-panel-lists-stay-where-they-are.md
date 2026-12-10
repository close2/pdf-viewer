# 6239 — The chrome's faces and the panel's lists stay where they are

Session 2754. Status: **accepted**. Principle 2 ("'Genuinely' is decided by measurement, never by
assumption"). Review 2309's P05 and P06; ADRs 1406, 1543, 6238.
Code: `crates/viewer-ui/src/bin/quorra/dispatch.rs` (the `panel lists` step at `Event::Opened`).
Measured by `crates/viewer-ui/tests/window_stages.rs`, which reproduces the readings below.

## Context

Review 2309 found two pieces of work on the path to page one that page one does not need.
`Chrome::new` parses the compiled-in chrome faces on the main thread before `EventLoop::new` (P05).
`Event::Opened`'s `gather` takes the panel's lists on the UI thread before the first `Resize` asks
for page one's render (P06). The round's brief was to move each off the path only if ADR 6238's
figure showed that it costs.

## Measurement

These are the quickest of nine windows per run, over six runs at loads of 46 to 102:

- `chrome fonts` read **2.36 to 3.23 ms**. That covers `Chrome::new` and two thread spawns.
- `panel lists` read **0.47 to 0.79 ms**.

Against the same runs, `EventLoop::new` read 45.5 to 174.9 ms, the surface 55.8 to 87.3 ms, and
the first present 147 to 395 ms after `main` began.

## Decision

**Both stay where they are, and both numbers are now banded.**

- `Chrome::new` is about one per cent of the time to the first present. Moving it to a thread
  would cost a join, plus a chrome that may not exist yet when the first frame draws. That
  machinery saves less than one run's spread of `EventLoop::new`.
- The panel's lists cost under a millisecond. The outline, the one list that could be large, is
  already read off this thread while the preparation thread holds it (ADR 1543).

**This is reopened by a band, not by a reading.** `window_stages_ms` holds the first, and
`panel_lists_ms` holds the second as a figure of its own. A document whose lists are large enough
to matter, such as a portfolio's `/Collection` or a long `/EmbeddedFiles` tree, is the case to
measure next. The gate's document is small.
