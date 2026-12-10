# Q2215 — May a ledger note carry a measured cost (a callgrind figure), or does it go the way of a corpus count?

Asked by round 2714, 2026-12-10. **Not blocking**: the figures stay where they are until answered.

## The situation

ADR 5861 took corpus counts and other renderers' figures out of the ledger's notes: "[a] count of a
corpus is not written into a note; the note names the census that prints it". Round 2711 applied it
and stopped at a third kind it does not name — a cost measured under callgrind or a clock and written
into a note as a fact. The rows carrying one today (`grep -nE 'callgrind|[0-9]%\*?\*? instructions|[0-9]
instructions' doc/conformance/ledger.toml` finds the first seven; §7.3.3's is a share of an
interpretation): §7.3.3 ("Worth 5.4% of interpreting `doc/todo/44`'s witness"), §7.7.3.2 ("+5120
instructions on a 14-page document"), §7.8.2 (two per-change instruction deltas), §8.6.5.5 ("36% of
one page in `libm`", "1.7 s to 11.4 s"), §10.7.4 (five rasterisation deltas), §11.3.6 ("two of three
pages being cheaper"), §11.4.4 ("ADR 1206 prices it") and §11.6.4.3 ("1 232 459 681 → 1 232 459 426").

Two readings of CLAUDE.md meet here. *Where knowledge lives* binds derived facts — counts, rates,
gate results: a figure is all three, it holds for the commit it was taken on, and no gate re-reads
it, so it decays exactly as a corpus count does. *On the tension between 2 and 4* asks that "[a]n
optimization must be justified by a benchmark and explained by a comment" — but that is the code's
comment, beside the optimization, and an ADR is the record that keeps a measurement's date and arms.
A ledger note says what the tree does about a clause; a cost is why a construction was chosen, which
is an ADR's job.

## The question

What becomes of a measured cost in a ledger note?

- **(a) It goes, as a count does.** The note keeps the claim and names the ADR that measured it and
  the example that re-measures it (`examples/callgrind_rasterise`, `callgrind_interpret`); a figure
  no ADR holds is first recorded in one (a record keeps its chronology), then removed. ADR 5861
  gains a fourth point.
- **(b) It stays, attributed.** A figure is the argument for a choice, not a state of the tree; each
  is phrased as what an ADR measured on a date ("ADR 1206 measured …"), never as a present fact.
- **(c) It stays as written.** ADR 5861's scope is what it says; performance figures are not counts.

**Recommended: (a).** The rule's own test is whether a command can produce the fact, and
`callgrind_rasterise` can; a figure the note states in the present tense is read as true of today's
tree, which is the decay ADR 0281 exists to prevent, and (b) keeps the number in front of the reader
who most needs the current one. The cost is one ADR for any figure that has none, and the note's
reader following one link to see the price.
