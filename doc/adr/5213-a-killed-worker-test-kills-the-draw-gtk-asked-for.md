# 5213 — The killed-worker test kills the draw GTK asked for, and asks for no other size

Session 2626. Status: **accepted**. ADRs 0734, 5005, 5021, 5022, 5070.

## Context

`viewer-gtk`'s `a_worker_killed_mid_page_is_replaced_at_the_readers_view` hit nextest's two-minute
bound in both of round 2623's full runs at load average 113, and passed alone in 46 to 110 s. Timed
by stage, 49.3 of its 49.9 s alone were one wait: "sent the page at the viewport".

The window starts its worker at construction, before GTK has sized the page area, so the opening
exchange answers at once with no page drawn. GTK's first size is the next exchange, and on the
hostile fan-out that is a raster the worker draws for tens of seconds. The test then asked for a
second size (500 × 700) and waited for it to go out — but a command is held behind the batch that
is out, so the wait was the whole of the first draw. Its length was the test's length, and under
load it was past two minutes.

The claim is a count and a state — a second worker, at the reader's page, and no third after the
reader's abort — and ADR 5070 says such a claim is not held by a wall clock.

## Decision

The test kills the worker that is drawing at GTK's size, as soon as that batch is out, and asks
for no other size. The premise it checks is unchanged: the worker is still busy when it is killed.
The two-minute `turn_until` is a hang guard only.

## Consequences

Alone the test takes about 1 s. With eight busy loops pinned to the four CPUs it was pinned to
(`taskset -c 28-31`), three runs passed in 0.9 to 1.5 s.
