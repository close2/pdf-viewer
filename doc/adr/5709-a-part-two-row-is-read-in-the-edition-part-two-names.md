# 5709 — A PDF/A-2 row is read in the edition part 2 names, and a sieve says which are left

Session 2688. Status: **accepted**.
Context: `doc/questions/Q49`, `A49`; ISO 19005-2 section 5.1 and section 6.7.4; ISO 32000-1:2008,
14.9.2.2; ISO 32000-2 §14.9.2.2; RFC 3066 section 2.1; RFC 5646 section 2.1; ADR 4609.

## Context

ISO 19005-2 section 5.1 makes a conforming PDF/A-2 file one that adheres to ISO 32000-1 as part 2
modifies it, and every part 2 row of `crates/pdf-archive` was first read in ISO 32000-2, the
edition the tree is written against. `Part::Two`'s comment said so in prose, with no way to tell how
many rows rest on a clause the editions word differently. `editions::SHIFTS` already holds where a
cited number is in the earlier edition; nothing held which rows had been *judged* there.

## Decision

1. **The list is a command.** `python3 tools/pdfa-editions.py` takes every implemented row binding
   a part 2 target, the ISO 32000-2 clauses its predicate (and the crate functions it calls, one
   level down) cites, maps each through `SHIFTS`, and compares the requirement-stating sentences of
   both editions' subclause by character-trigram similarity, with the vocabulary ISO 32000-2
   renamed throughout folded first. It lists the rows with a sentence in one edition and not the
   other, and the rows whose predicate cites nothing, by veraPDF part 2 corpus reach; `--count`
   prints both numbers and `--row` the sentences. It is a sieve that errs towards listing: a listed
   row is one a person reads in both editions.
2. **A reading is data beside the table.** `editions::READ_IN_BOTH` names each row read in both
   editions and what the reading found — written against ISO 32000-1:2008, or a difference no
   verdict of the row reaches — and a test holds every entry to an implemented part 2 row. The
   sieve subtracts it. An entry is added for a reading, never to shorten the list.
3. **The first rows moved are the language identifiers.** Section 6.7.4 names ISO 32000-1:2008,
   14.9.2 by number, whose identifier is the empty string or an RFC 3066 tag; ISO 32000-2 narrowed
   it to BCP 47. `en-a` is an RFC 3066 tag and no BCP 47 one, and a PDF/A-2a file stating it was
   failed. Both rows now ask `pdf_model::structure::rfc_3066_language_tag`, the grammar PDF/UA-1
   already read privately (ADR 4609), now one public function both use.

## Consequences

The count in `Part::Two`'s comment is a command, not a number. The converter's language repair
(`pdf-transform`'s archive `languages.rs`) still writes BCP 47 tags; they are RFC 3066 tags too, so
it produces no non-conforming file, and widening what it keeps is the converter lane's to decide.
Reopened if the trigram threshold is shown to pass a difference that changes a verdict: the
remedy is a lower threshold, not a reading.
