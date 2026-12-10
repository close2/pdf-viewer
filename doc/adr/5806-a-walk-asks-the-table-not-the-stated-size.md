# 5806 — The unpruned closure asks the table, a stream section keeps no free room, and revision copies are charged

Session 2700. Status: **accepted** and **built**. Context: ISO 32000-2 §7.3.10, §7.5.6, §7.5.8,
CLAUDE.md principle 3; review 2490 findings N08 and N10, review 2498's R03.
Code: `crates/pdf-syntax/src/serialize/closure.rs` (`copy_closure_with`),
`crates/pdf-syntax/src/xref.rs` (`read_xref_stream`), `crates/pdf-syntax/src/version.rs`
(`REVISION_TABLE_ENTRIES`, `stated_versions_within`), `crates/pdf-syntax/src/repair.rs`
(`REVISION_TABLE_ENTRIES`), `crates/pdf-archive/src/repairs.rs` (`CUTS`).
Tests: `pdf-syntax` lib `serialize::closure::tests::an_unpruned_closure_walks_the_table_not_the_stated_size`,
`xref::tests::a_stream_sections_free_records_keep_no_room_after_the_read`,
`version::tests::earlier_revisions_tables_are_copied_under_one_allowance`.

## Context

N08: the serializer's unpruned closure asked every number below the trailer's `/Size`, and `get`
cached a null for each: four billion lookups from a three-object file. N10: `walk_revisions` keeps
every section until it has walked the chain, and a cross-reference stream section reserved room
for its free records too (192 GiB of address space over 1024 sections); `stated_versions` copied
the cumulative table for every revision whose catalog moved.

## Decision

1. The unpruned closure walks `xref().object_numbers()` below `/Size`. A number the table does not
   name is §7.3.10's undefined object, copied by no one. The finding's second half (no null cached
   for an unnamed number) is not taken: nothing asks such a number now but a reference the file's
   own bytes state, which the file's length bounds.
2. A stream section's in-use list is shrunk to its length once read; a section of in-use records
   alone has no room to give back, and the call is then nothing.
3. Copies of earlier revisions' tables are one `Allowance` per question,
   `syntax/revision-table-entries`, of twice `MAX_XREF_ENTRIES` (a choice: the copies cost at most
   twice the table `read` built). Past it no earlier catalog is read and the cut is recorded, so a
   version answered without them says it was not read whole.

## Consequences

- The fail-first plants are held small (a /Size of a million, 100 000 free records, an allowance
  of one entry) so the failing runs fit a shared machine.
