# 6229 — A superlative read and kept is listed with its reason, and the unread are held at zero

Session 2753. Status: **accepted and built** (`tools/superlatives.py --gate`,
`conformance`'s `superlatives` test). Context: ADRs 0281, 0882, 1023, 1427; `CLAUDE.md`, *Where
knowledge lives*. Amends ADR 1427 §1's "It is a reading list and never a gate".

## Context

ADR 1427 built `tools/superlatives.py` as a reading list and declined to make it a gate, because
whether "first" means first in time or first in rank is a question about English. The reading list
then grew to 70 sentences with nobody reading it: 31 in `oracle.rs`, 3 in `corpus.rs`, 36 in the
ledger's notes. Read one by one, they were three kinds.

- **Claims over a growing population**, about two dozen, nearly all in `oracle.rs`: "the tightest
  pair this group has measured", "the largest single fall this list has had", "the tenth and
  eleventh time a group's name in this file". Each was true when written, and some were history
  that ADR 1023's comment rule already cuts.
- **The tool's false positives**, most of the ledger's 36: a bare "ever" that is negative polarity
  or a frequency ("only ever multiplied", "if a page is ever contradicted"); "first" as an ordinal
  ("the first element of the file's identifier array", "converting first and compositing on the
  device"); a possessive that names something a population owns ("on the gate's panels"); the
  name of a per-page quantity ("first rung", "closest pair", "worst tile") or a defined term
  (ETSI's "best signature time", the corpus's "first pages"); and a ladder, which is one page's
  rungs at fixed scales and cannot grow.
- **Hits the tool missed.** It read only a sentence's first rank word, so "first rung … the
  highest of any page in this group" was never seen as a claim about the group.

## Decision

1. **The real claims are rewritten as what is**: the rank dropped where the sentence's point
   survives without it, or written about a named member, or deferred to the ADR that holds the
   figure. A trap or a reason stays, only its count or its rank goes.
2. **The rules are narrowed and widened, each with a planted sentence.** Every rank word in a
   sentence is tried, not only the first; a bare "ever" and a quantifier's "yet" no longer make a
   scope; "first" needs its population after it ("the first page in this group") or "first time";
   a possessive scope counts only before the rank ("the corpus's heaviest page"); quantity names
   and defined terms are not ranks unless a population follows a quantity name at once ("the
   closest pair on the list"). `--self-test` holds 23 planted sentences, each rule both ways.
3. **What a reader settles goes into `READ`**, the tool's list of sentences read and kept, each
   keyed by its source and the start of its text and carrying the reason it stays. An edit to the
   sentence puts it back on the reading list. An entry no hit matches fails as stale.
4. **`--gate` fails on an unread hit or a stale entry**, and `tools/conformance/tests/superlatives.rs`
   runs it with the self-test, holding the unread at zero as `ledger_notes.rs` holds the notes'
   session ordinals. ADR 1427's English question is still a person's to answer. The gate only makes
   sure somebody answered it.

## Cost

A sentence that is a false positive for a reason no rule states costs a `READ` entry and its
reason, and editing it costs reading it again. The rules are English heuristics: a claim phrased
outside them ("dominates", "ahead of everything") is not found, as before. Counts over the corpus
that are not superlatives ("295 annotations across the corpus's tagged first pages") are a
different class. They are `--bin undenominated`'s, and this gate does not see them.
