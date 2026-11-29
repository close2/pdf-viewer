# Q1412: Which exit status marks a partial result, and which an internal failure?

Asked by round 2397 (review `doc/reviews/2397-transform-cli-audit.md`, findings `2397-C08` and
`2397-C14`). This blocks nothing: fix group G2 takes C03, C06 and C07 first.

## The situation

RFC 0002 section 4.4 gives `quorra-transform` five statuses: 0 clean, 1 usage, 2 "the operation
did not produce usable output", 3 written with warnings, 4 refused by name. Two outcomes have no
row of their own:

- **Some outputs written, some refused.** `render --pages 1-10` with one page over `--max-pixels`
  writes nine files and exits 4, the status of a merge that wrote nothing. `images`, `split` and
  `attachments --save-all` behave the same way. A script can tell the two apart only with
  `--report=json`.
- **This program could not run.** A missing confined worker, a broker that stopped and no thread to
  draw on all exit 2, the status a batch reads as "this document defeated us". A panic exits 101.

## The options

1. **Two new statuses**: 5 for "refused in part, some outputs written", and 6 (or poppler's 99) for
   "this program could not run". The round's recommendation: each is an event a script acts on
   differently: keep the outputs, or stop the batch rather than quarantine its documents.
2. **Keep the five statuses** and say in the usage and in RFC 0002 that exit 4 can come with
   files written and exit 2 can be an installation failure, with `--report=json` as the way to
   tell.
3. **One new status** for the internal failure only, leaving the partial result on 4 with the
   usage text saying so.
