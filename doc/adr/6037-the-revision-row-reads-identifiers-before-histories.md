# 6037 — The revision row reads identifiers before histories

Session 2729. Status: **implemented**. Context: `crates/pdf-archive/src/table/metadata.rs`
(`file_identifier_changes_with_history`), ADR 5581, ADR 6013; ISO 19005-2 section 6.6.5, ISO
19005-4 section 6.7.4; ISO 32000-2 §7.5.6; principle 2's rule that an optimisation carries its
measurement.

## What the clause compares

Read again in `doc/pdfa/`: both subclauses state one conditional sentence — where an
`xmpMM:History` entry is added to a conforming file, the changing identifier of the trailer's `ID`
is modified according to section 6.1.3. It compares two revisions of one file, and it is an
implication: an update that moved the identifier satisfies it whatever its history says. Nothing in
it asks for a revision read as written alone; it asks for two histories only where two revisions
state the same changing identifier.

## The cost

`Document::each_revision` reads each revision through empty object caches, which is what makes a
revision's numbers name its own bytes. The row read every revision's catalog and packet, so a file
of one revision — which has no pair to compare — still paid one catalog read through cold caches:
0.5 s on `bug1978317.pdf` (65 563 objects, one cross-reference stream, its catalog in an object
stream), the dearest predicate of its report.

## Decision

1. **A first walk reads no object.** It records, for each revision whose trailer names `Root`, the
   second string of a two-entry `ID` as it stands — direct, absent, or stated by reference.
2. **Only where two catalog-naming revisions could state the same identifier does the second walk
   run**, and it is the comparison as ADR 5581 built it. The test is over *any* two such revisions,
   not consecutive ones, and an identifier by reference may equal any other: a revision whose
   `Root` names no dictionary is passed over, which pairs its neighbours, so the gate is a superset
   of the pairs the comparison can form, and no finding is lost.
3. Each revision's history is read at most once and carried to the pair it closes, as before.
4. `a_history_is_read_only_where_the_identifier_was_kept` counts the histories read: none for one
   revision or a moved identifier, two for a kept one. It failed first (exit 101) on a plant that
   ran the second walk unconditionally.

## Numbers

`perf stat -e instructions:u` of `examples/cost.rs` at PDF/A-4 (the machine is shared):

| | before | after |
|---|---|---|
| `bug1978317.pdf` | 7.94 G | 6.55 G |
| the thirty dearest files of round 2726's survey, summed | 82.19 G | 80.96 G |

Over both corpora (`corpus_cost --threads 4`, 1 477 files), the row was the dearest stage of 173
files (3.7 s in them) and is now of 95 (0.09 s); it left the population's thirty dearest stages,
where it stood at 6.2 s. Reports are unchanged: `--test corpus` holds missed and over at zero.

## Consequences

A file whose updates keep the identifier still reads each catalog-naming revision once through cold
caches, the newest included, though the document already holds the newest. Sharing an unchanged
object's read between revisions is `pdf-syntax`'s `as_of` to offer — entries whose location did
not move name the same bytes — and is not taken here: in the 95 files where the row is still the
dearest stage it costs at most 6.8 ms.
