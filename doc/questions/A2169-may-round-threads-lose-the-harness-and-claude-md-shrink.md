Status: complete
Given: 2026-12-10, in conversation — transcribed by the round
Owes: apply review 2668 items 3.2–3.4 — (1) start round threads as the `round` agent type where T3 allows it, else omit unused connectors/plugin skills in round settings; (2) apply `doc/reviews/2668/CLAUDE.md.diff` and `doc/reviews/2668/environment.md.diff` (moving full machine details and owner quotes verbatim to `doc/environment.md`); (3) allow rounds to delegate mechanical gate waits to a child on Sonnet that copies results verbatim and judges nothing (ADR 5549 item 2)

> Q2169 : agreed on all points

Reading: All three recommendations are accepted:
1. Tool set: option (a) where T3 allows starting round threads as the `round` agent type, else option (b) omitting connectors and plugin skills from round threads.
2. `CLAUDE.md`: shrink per `doc/reviews/2668/CLAUDE.md.diff` with full machine details and the two 2026-11-03 owner quotes moved verbatim to `doc/environment.md` (`doc/reviews/2668/environment.md.diff`).
3. Model policy: Sonnet for mechanical gate-wait children that copy results verbatim and make no judgments.
