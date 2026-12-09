# 5621 — The history row is the whole-file rewrite's

Session 2677. Status: **accepted**. Context: ADR 5581, ADR 3971, ADR 0955; ISO 19005-2 section
6.6.5, ISO 19005-4 section 6.7.4; ISO 32000-2 §14.4.

## Context

ADR 5581 made `metadata/file-identifier-changes-with-history` a checked row and left the
converter's census naming it: the converter had no considered answer. The sentence is conditional —
where an `xmpMM:History` entry is added to a conforming file, the second string of the trailer's
`ID` is modified — and the validator reads it across consecutive revisions of one file.

## Decision

1. **The row is a `WRITER_EMITS` row**, the metadata family's own slice of that table
   (`archive/decision/metadata.rs`), joined to the serializer's rows by the same `concatenated`
   construction the other three tables use (ADR 2634).
2. **Why it cannot fail on the output.** Every conversion is written whole by
   `pdf_syntax::serialize`: one cross-reference section, no `/Prev`, so the validator's reading
   finds no earlier revision to compare. A source failing the row on an update of its own is
   answered by the same rewrite, which leaves the update's revision behind.
3. **Why the conversion's own entry keeps the sentence.** Read across the source and the output,
   the conversion adds entries of its own (the header, the removals it records). The output keeps
   the source's permanent identifier (ADR 3971) and states as the changing one a digest of the bytes
   written; those bytes hold the added entry and the source's do not, so the two changing
   identifiers differ.

## Consequences

The census list is empty again. `tests/archive.rs`'s
`a_history_entry_added_moves_the_changing_identifier_of_a_file_written_whole` converts a source
updated once under an unchanged `ID` and holds the output to one revision, the source's permanent
identifier and a changed second string. Reopen if the converter ever writes by §7.5.6's update.
