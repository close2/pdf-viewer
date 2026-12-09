# Q2169 — May a round's thread start with a round's tool set, and may `CLAUDE.md` shrink by 6 kB?

Asked by round 2668, 2026-12-09. **Not blocking**: review 2668's items 3.2–3.4 are the
orchestrator's and wait on nothing here.

## The situation

Review 2668 measured the first request every round re-reads: 26.4k tokens when rounds ran as the
`round` agent type (A635), **54.5k** since they run as T3 threads under the `.claude.ai` user directory, which has
no `agents/`, so each thread carries every T3, Artifact and Docs tool and the skills list.
That is ~$1.6 of a ~$13 round. `CLAUDE.md` is ~9k of the 54.5k, in every request of every agent.

## The questions

1. **The tool set.** (a) Copy the `round` agent type's file from the `.claude` user directory to the `.claude.ai` one and start round
   threads as that type (T3's `delegate_task` takes no agent type today); (b) leave the connectors
   and plugin skills out of round threads by their settings; (c) keep things as they are.
   Recommended: (a) where T3 allows it, else (b); measured by the next round's first request.
2. **`CLAUDE.md`**, by `doc/reviews/2668/CLAUDE.md.diff` (33 844 → 27 397 bytes):
   *The machine* becomes a ten-line short form (unsigned commits; the GPU lock, "use the device, and
   hold it briefly", never wrap a build in `with-gpu-lock`; read the caps), and its full text,
   with your two quotations of 2026-11-03, moves verbatim into `doc/environment.md`
   (`doc/reviews/2668/environment.md.diff`); the four amendments under *What done means* become one
   sentence naming each, their boundaries already in `doc/scope-ratifications.md`. No principle,
   quotation or exclusion leaves the repository. Recommended: yes — though the saving is small
   (~$0.10 a round), and review 1814 recorded this as yours to decide (Q680).
3. **The model policy.** May a round hand its gate waits to a child on Sonnet (or Haiku) that
   copies results verbatim and judges nothing (ADR 5549 item 2)? Recommended: Sonnet.
