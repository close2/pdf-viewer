# 5070 — The wall-clock assertions outside the harness: which claim time, and which a count

Session 2608. Status: **accepted**. ADRs 5021, 5022, 4998, 4520, 0704; record 2602's Left 1.

## Context

ADR 5022 left the wall-clock assertions outside the conformance harness unswept (`grep -rn
"elapsed() <" crates`). Record 2602 named five: `viewer-gtk`'s confined Escape (250 ms, twice) and
take-back (5 s), `viewer-device`'s 510 ms, `pdf-script`'s 2 s, `pdf-model`'s `page_tree_nodes` 1 s.
The same grep also finds `pdf-script`'s 5 s beside the 2 s. The question for each is ADR 5021's:
is time the claim, or does a count carry it and the clock only guard a hang?

## Decision

- **`viewer-device`'s 510 ms reads no clock.** It compares a constant `Duration` built from the
  owner's measured frame times with the bar the defect used to have: it states the case's premise
  (every frame is under the old bar) and no machine can move it. It stays.
- **`viewer-gtk`'s Escape bounds are time, and stay.** The claim is that the key returns without
  waiting for the worker it ends — a latency the reader feels — and what it is set against is a
  worker that does not finish for minutes. Four loaded runs passed.
- **`viewer-gtk`'s take-back is a verdict.** What it claims is that the interrupt, not the draw's
  end, took the drawing thread back; the window now counts the draws that came back by their
  interrupt (`interrupted`), the test asserts one, and the five seconds are gone — `turn_until`'s two
  minutes are the hang guard.
- **`pdf-script`'s 2 s is time**: the budget under test is a wall clock, due at 100 ms however the
  processor is shared, and two seconds is twenty times it where the loop left alone runs 8.1e9
  iterations. **Its 5 s sibling is a count**: the claim is `ran.steps` past the step budget, so the
  clock is a thirty-second hang guard, as ADR 5021's are.
- **`pdf-model`'s 1 s is a count**: the defect it records — a cycle walked as a subtree — makes
  `pages.len()` hundreds of thousands, and the first assertion reads it. Planted (`closes_a_cycle`
  answering false) it failed on the count, 448 958 pages against 3, in 0.47 s; the clock is removed.

The calibrated load is record 2604's: the test binary and eight busy loops pinned to one processor
(`taskset -c 30`), the confined window's worker inheriting the pin.

## Consequences

`grep -rn "elapsed() <" crates` still finds the clocks that are claims; each now says which it is
beside the assertion. A clock claim that fails on load is answered by ADR 5022's remedy — a count
the test can read — and never by a wider bound.
