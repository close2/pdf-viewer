Status: owes work
Given: 2026-12-09, in conversation — transcribed by the orchestrator
Owes: measure the print worker's size and its `hello` start before and after round 2635 on the notebook; if round 2635 slowed it, the `github-windows-latest` row moves by that measured cost with the cause named in the ADR; otherwise recompute the row by ADR 5223's rule 3 over all six warm starts (option 1)

> Q2138: Measure, then widen

Reading: neither option 1 nor 2 as asked. Both judged starts of run 48214178139 read high (5.446, 5.521 against 4.07–4.55 in the two runs before), and round 2635 moved image decoding into the print worker, so a larger program to load is a cause in the tree that the question did not measure. Widening to 6.63 ms without that reading would absorb a real cost unnamed. The measurement comes first; the band then moves by whichever reading it gives.
