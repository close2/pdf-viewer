# Q2326 — How exact must the in-process decoder's abandoned bound be?

Source: round 2825; review 2317 finding C07; ADR 6696; ADRs 1447 and 3289.
Status: **open** — answered when `A2326-how-exact-must-the-in-process-decoders-abandoned-bound-be.md` exists beside this file.

## What was found

`pdf-sandbox`'s in-process path (`crates/pdf-sandbox/src/in_process.rs`, `on_a_kept_thread`) runs a
JBIG2, JPEG 2000 or `DCTDecode` decode on a kept thread and stops *waiting* for one that spends its
processor-time budget. The decode itself cannot be stopped — neither `hayro_jbig2` nor
`hayro_jpeg2000` can be asked to — so it is *abandoned*: left running, holding a core until it ends,
and it may never end (ITU-T T.88 sections E.3.4 and 6.5.5, ADR 1447). `MAX_ABANDONED` (2) is meant to bound
how many such threads run.

It does not bound them exactly. The check (`ABANDONED >= MAX_ABANDONED`) is made as a decode starts
and the count raised only when one overruns, so decodes that start together — a page's images on
`rayon`'s pool (ADR 3289) — all pass it. The most left running is `MAX_ABANDONED - 1` plus the
callers that were waiting at once: on this machine's pool, a dozen or more cores. Every decode after
them is refused (`SandboxError::TooManyOverran`). ADR 6696 states this bound where the constant is
defined and declined the review's change; the choice between the three shapes below is a trade
between the budget's exactness (principle 3) and drawing ordinary pages (principle 2), so it is the
owner's.

## The question

Which shape should the abandoned bound take?

- **(a) Keep the bound on what starts (today, ADR 6696).** Ordinary decodes run as wide as the pool;
  a document of hostile images costs at most `MAX_ABANDONED - 1` plus the pool's width of cores, once,
  and every later decode is refused. *Costs*: the stated budget is not exact — the excess is real,
  bounded by the core count, and paid only by a document whose images overrun together. Nothing to build.
- **(b) Reserve a slot before each decode** (the review's change: `fetch_update` before the work,
  released on completion). The bound becomes exact. *Costs*: every in-process decode holds a slot from
  start to finish, so at most two run at once and the third is refused with `TooManyOverran` though
  nothing overran — a page of three ordinary JPEGs on the first-page path draws an image wrong. Raising
  the slot count to the pool's width restores the width and with it today's excess, so (b) is exact
  only by being narrow. About a day: the reservation, its release on every exit, a test that eight
  barrier-released overrunning decodes never leave more than two running, and the refusal's sentence.
- **(c) Check at abandonment instead**: count a decode only when it overruns, and if the count is
  already at the cap, keep the caller waiting rather than abandon it. The bound becomes exact without
  narrowing ordinary decodes. *Costs*: a caller whose decode never ends (ADR 1447's T.88 loop) waits
  for ever, so its page — and, on the window's render path, the window — never finishes: a hang traded
  for a core. About a day, and it would need its own bound on the wait, which is (a) again.

**Recommendation: (a).** The excess is bounded by the machine, not by the document, and is paid once
per process; (b) refuses ordinary images to bound a cost no ordinary page pays, and (c) turns a lost
core into a hung page. The exact bound belongs to the sandboxed path, which kills its worker and is
already the default (`Isolation::Sandboxed`); a decoder that can be asked to stop would make (b) free,
and is the trigger to reopen this.

**Meanwhile** the tree is (a), as ADR 6696 left it; nothing was built for this question.
