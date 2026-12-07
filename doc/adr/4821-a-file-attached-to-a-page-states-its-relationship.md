# 4821 — A file attached to a page states its relationship

Session 2577. Status: **accepted**. ISO 32000-2 §7.11.3 (Table 43), §7.11.4, §12.5.6.15, §14.13;
ISO 14289-2 sections 8.9.2.4.10 and 8.14.2; ADRs 4346, 4765.

## Context

ISO 14289-2 section 8.9.2.4.10: "When a file attachment annotation … references a file
specification dictionary …, the file specification dictionary shall include an AFRelationship
entry." `pdf-transform attachments --to-page` wrote `/AFRelationship /Unspecified` on the
specification its annotation references; the viewer's attach (`Edit::Attach` with
`AttachHome::Page`) wrote none. ADR 4765 made the save name the gap, so attaching a file to a page
of a part 2 document and saving removed the claim (`Unshown::AnnotationTypeRefused`).

## Decision

`pdf_model::attachment::filing::annotated_file_specification` is the one writer of a page's file
specification: [`file_specification`]'s entries and `/AFRelationship /Unspecified`. The viewer's save
and `attachments --to-page` both call it; a file filed in the `EmbeddedFiles` tree keeps
`file_specification`, because Table 43 makes the entry optional and nothing in 14289-2 asks it
there.

The value is Table 43's own: "Unspecified shall be used when the relationship is not known or cannot
be described using one of the other values". A person attaching a file to a page has said where it
goes, and every other value (`Source`, `Data`, `Alternative`, `Supplement`, …) is a claim about the
file this program would invent. The entry is written whatever the document claims: Table 43's
default is the same value, so a file that claims nothing reads as it did.

No `/AF` is written. Section 8.9.2.4.10 asks only the entry; section 8.14.2's associated-file
recommendations ("should") apply to files that supplement or replace content, which a person's
attachment is not known to be.

**No host-supplied value yet.** `Edit::Attach` carries no relationship field: no host offers a
person the choice, and a field nothing sets would cross the confined protocol and the C ABI as a
constant. When a host asks the person, the field joins `Edit::Attach` and this default becomes its
`None`.

## Consequences

A saved page attachment keeps part 2's claim (`viewer-core/tests/pdf_ua_claim_on_save.rs`, which
failed first). `AnnotationTypeRefused` for a file attachment now names only an *imported* one whose
specification states no relationship.
