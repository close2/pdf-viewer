# 6014 — Three sentences recorded as stating no requirement state one

Session 2726. Status: **implemented**. Context: `crates/pdf-archive/src/coverage.rs`'s readings,
the 95 sentences carried as `Carried::StatesNoRequirement`; ISO 19005-4 sections 6.5.2, A.1 and
B.1, read in `doc/pdfa/` (cited, not quoted: `doc/third-party-data.md`).

## The reading

Each of the 95 sentences was found in its part and its verb read. 92 are what their reason says:
a *should*, a *may*, a definition, a NOTE, or a sentence about the standard's own text (the two
"the list is not exhaustive" sentences of part 2 section 6.6.5 and part 4 section 6.7.4 bind the
reader of the standard, not a file). Three are not:

- **Part 4 section 6.5.2, the timestamp sentence.** Its condition is a timestamp added to a
  signature, and the sentence then requires that such signatures and timestamps comply with one
  of ISO 14533-3's two PAdES-T profiles. The recorded reason called it conditional on a need no
  file states; but the condition is a timestamp, which the file does state, so a timestamped
  signature can fail it. It narrows `signatures/pades-profile` (any PAdES profile) to PAdES-T for
  those signatures, so it is a row of its own. The profile is in ISO 14533-3, which this project
  does not hold, so the row is `Check::Unchecked` and says so.
- **Part 4 Annex A.1 and Annex B.1, the writer sentences.** Each says that a conforming writer of
  the flavour *shall* be able to write files meeting that flavour's requirements. The recorded
  reason called it the definition of a term. It is an obligation on a program, the same shape as
  the processor sentences beside it, which were already rows of `Check::Processor`. Two
  `Check::Processor` rows carry them now; this project's writer is `pdf-archive-convert`.

Two neighbours were read and kept: part 4 section 6.5.2's long-term sentence and section 6.5.3's
last sentence are conditional on a purpose — a need for long-term validity — that no file states, and section 6.5.2's basic-signature sentence names profiles the row above already admits.

## Decision

Three rows: `signatures/timestamped-signature-meets-a-pades-t-profile` (Unchecked),
`conformance/an-embedded-files-writer-writes-the-flavour` and
`conformance/an-engineering-writer-writes-the-flavour` (Processor). The three sentences are
`Carried::By` those rows. `every_sentence_names_a_row_cited_at_its_own_clause` failed first, on
the sentence naming a row the table did not yet hold.

## Consequences

No file's verdict moves: an Unchecked row and a Processor row judge no document. The converter's
census reads both kinds as never a refusal, and `doc/pdfa-remedies.md` lists the three there.
92 sentences stay recorded as stating no requirement.
