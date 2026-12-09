# 5581 — A history entry added is read from two revisions of the file

Session 2672. Status: **accepted**. Context: ADR 0929, ADR 0964, review 2341; ISO 19005-2 section
6.6.5, ISO 19005-4 section 6.7.4; ISO 32000-2 §7.5.6.

## Context

`metadata/file-identifier-changes-with-history` was `Check::Unchecked`. Both subclauses state one
conditional sentence: where an `xmpMM:History` entry is added to a conforming file, the changing
identifier — the second string of the trailer's `ID`, which section 6.1.3 of each part sends to ISO
32000-2 §14.4 — is modified. ADR 0929 found the earlier revision in the file and unreachable: the
condition needs the earlier revision's *packet*, so an object resolved as of an earlier section.
ADR 0964 and the row's reason then priced a prefix route blocked on where a revision ends.

Neither blocker stood on this tree. `pdf_syntax::xref::walk_revisions` hands over the table each
revision left, and `Document::as_of` reads the same bytes through one — `Document::version` already
uses both for Table 29's `/Version`. Both were crate-private.

## Decision

1. **`pdf_syntax::Document::each_revision`** (`crates/pdf-syntax/src/revision.rs`) is the public
   face of those two: each revision as a `Document`, oldest first, nothing for a scanned file. It
   is not a second reader of the file's structure, which is what ADR 0929 refused.
2. **The row is `Check::Implemented`.** For each pair of consecutive revisions that each state a
   catalog: when the later history holds an entry the earlier does not (a multiset comparison, so a
   replacement is an addition and a reordering is not) and both `ID`s are two entries whose second
   is equal, it fails, once per such revision.
3. **Passed over, not failed**: a revision with no catalog (every linearised file's main section,
   which Annex F makes the base an update lays over); an `ID` that is not two entries (section
   6.1.3's row); a history that is not a sequence (the data-model row).
4. **Part 2's sentence is not outside validation.** TechNote 0010's A021 pertains to section 6.6.6
   and resolves that requirements *on the property* are the writer's; this sentence requires
   nothing of the property, and section 6.6.5 is not among those A021 names.
5. The converter's census (`crates/pdf-transform/tests/archive_unconsidered.txt`) names the row:
   the archive lane owns its answer. Its output is a single revision written whole, so the row
   cannot fail on it; the answer belongs in `archive/decision/metadata.rs`.

## Consequences

The corpus cannot rank it: no veraPDF witness sits under section 6.6.5 or 6.7.4, and `missed` and
`over` are unmoved. The tests are fixtures, each planted back and seen to fail.
Reopen when a corpus file appends an update whose earlier revision opens with no catalog for a
reason other than linearisation.
