# 4229 — The launch gate turns onto a page read ahead, and back onto the page just left

Session 2448. Status: **implemented**; the two figures are printed, and judged once their bands
are taken. Context: `doc/questions/A1203` ("measuring forward and backward turns in the launch
gate"); ADRs 4227 and 4228; `crates/viewer-ui/tests/launch_path.rs`'s `page-turn` phase.

## Context

The launch gate's page-turn phase times five arrow keys on a viewer that has drawn page one, each
from the key to the frame (`turn_ms`). It is the only gate that turns through `viewer-core`: the
turn walk (`turn_path`) interprets with `pdf-model` alone and never meets the read ahead or a kept
page. The owner asked for the forward turn and the turn back to be measured.

## Decision

**The same child measures two more gestures, on a viewer of its own**
(`turns_read_ahead_and_back`), after `turn_ms` has been taken exactly as before, so that figure
and its bands mean what they meant:

- `turn_ahead_ms`: the same number of forward turns, each made after the page was read ahead as a
  host reads it — `Viewer::read_ahead` once the frame in front is answered, `ReadAhead::read` on a
  thread of its own, `Viewer::read_ahead_done` — with only the key and its frame timed;
- `turn_back_ms`: the same number of turns back, each onto the page just left (back timed, forward
  untimed).

Each has its `slowest_` beside it, as `turn_ms` does. A fresh viewer, because the first one's
memo has seen the pages and a turn onto a page whose images are already decoded is not the turn a
read ahead saves. The device is the one `turn_ms` drew on.

**Printed, and not judged yet.** A band is this machine's and is taken from runs of the gate
(`tools/bands.sh retake`), and a band taken by the round that introduces the figure would be a band
around one sitting. The parent prints both under the turn with the words "read ahead" and "turned
back"; `turn_ms` stays judged against its band, which is what holds this round to "a turn miss is a
regression until an A/B against main clears it".

## Consequences

- The phase does twice the turns it did, so its child runs about twice as long; nothing a clock
  band holds is inside the added part.
- A row of one page states `turn_ms = none` and has neither figure, as before.
- Taking the two bands is the next round's work on this gate, and then a read ahead that stops
  saving shows as a figure out of its band rather than as a number nobody reads.
