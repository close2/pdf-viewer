# 5741 — The sieve's part 2 rows read in both editions, and the checks given their clause

Session 2692. Status: **accepted**.
Context: ADR 5709; ADR 0964; ISO 19005-2 section 5.1; ISO 32000-1:2008, 7.4.9, 8.6.5.5, 7.8.3;
ISO 32000-2 §7.4.9, §8.6.5.5, §7.8.3; `TechNote 0010` A003; pdf-issues Issue #839.

## Context

ADR 5709 built the sieve, `python3 -B tools/pdfa-editions.py`. It lists the implemented part 2 rows
whose cited ISO 32000-2 clauses state a requirement ISO 32000-1:2008 does not, or the reverse, and
the rows whose predicate cites no clause at all. A row it does not list has not been compared, and
an uncited row cannot be compared.

## Decision

1. **A check names the clause its objects come from.** Thirty-nine predicates that cited no
   ISO 32000 clause now name, in their doc comment, the ISO 32000-2 clause that defines what they
   judge: numeric and string objects, the `q` stack, action types, annotation flags, output intents,
   predefined CMaps and the rest. The sieve can then compare them. Left uncited, each for a reason:
   the XMP rows, whose subject is ISO 16684 rather than ISO 32000; `HTP`, which neither edition's
   graphics state table names; PostScript XObjects, which ISO 32000-2 has no heading for; and
   `icc-profiles-claim-a-permitted-edition`, whose key is the ICC texts' own (ADR 0964).
2. **Every row the sieve then listed with corpus reach was read in both editions** and entered
   in `editions::READ_IN_BOTH` with what the reading found. No verdict moved. In most rows, part 2
   states the verdict in its own words and the base standard supplies only the objects, which both
   editions define alike. Where the editions do differ, the difference is a PDF 2.0 addition, or a
   reader's duty, or a writer's rule that no part 2 row judges.
3. **Two comments read the wrong edition, and now say which one binds.** The Profile ID predicate
   said ISO 32000-2 §8.6.5.5 sends a profile to the ICC edition its header names. Issue #839
   strikes that sentence, and ISO 32000-1:2008's 8.6.5.5 ties a profile to the PDF version instead,
   so the key is the ICC texts' own, as `IccEdition` already said. The CIEJab constant leaned on
   ISO 32000-2 §7.4.9's exclusion, but ISO 32000-1:2008's 7.4.9 admits enumerated colour space 19
   by name. For part 2 the prohibition is therefore ISO 19005-2 section 6.2.8.3's own sentence.
   Neither verdict changes.

## Consequences

`--count` after: 12 rows differ, all of veraPDF part 2 corpus reach 0, and 14 are uncited for the
reasons above. Reopened by a row whose verdict a reading in ISO 32000-1:2008 would move. The remedy
is that row's predicate, written against the 2008 text with a test from it that fails first, as
ADR 5709 did for the language identifiers.
