# 4021 — An update of nothing appends nothing; trailer entries alone are refused on a table

Session 2371. Status: **accepted**. Context: review 2363 finding W02; ISO 32000-2 §7.5.4, §7.5.6,
§7.5.8.

## The decision

1. `incremental_update_extending` with no replacement, nothing freed and no trailer entry returns the
   file as it is: no section is appended.
2. An update of trailer entries alone, to a file whose newest section is a table, is refused by name
   (`UpdateError::TrailerOnly`). A stream section still writes it: it lists its own entry.
3. `ViewState::save` says so in `Written::unchanged`, and the viewer's save reports "there was nothing to
   save" beside the `Event::Saved` that hands the host the unchanged file — a save-as still writes one.

## Why

§7.5.4: "Following this line shall be one or more cross-reference subsections". The writer appended
`xref` and a trailer with no subsection whenever a view saved with no edit, which qpdf reads as damaged,
and each such save added another. A section with no subsection is not one the clause describes, so
nothing is written. For trailer entries alone on a table there were two other choices: a subsection
`N 0` with no entries, which the clause does not clearly admit, and restating an unchanged object's
entry, which writes what nobody asked for and cannot be done where that object is compressed. No caller
in the tree sends trailer entries without an object (the `/Info` path always writes its dictionary),
so the refusal costs nothing today and keeps the rule legible.

## The tests

`crates/pdf-syntax/tests/update_numbering.rs` (both forms of an empty update; trailer-only refused on a
table and written on a stream), `crates/pdf-model/tests/save_with_nothing_to_write.rs` and
`crates/viewer-core/tests/save_with_nothing_to_write.rs`. The first and the viewer's failed before.
