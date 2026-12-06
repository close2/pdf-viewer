# 4741 — A page's field names cross the confined wire and the C ABI as links

Session 2565. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 4657, 4693; ISO
32000-2 §12.7.4.2.

## Context

ADR 4693 made `FormField::name` a `QualifiedName` and left two boundaries that wrote every field's
name out as text. The confined process's wire wrote each field's parent's qualified name as text and
its partial name; `viewer_ffi::Form` held each field's qualified name, its shown name (the same text
where the field has no `/TU`) and a copy of its `/T`. On B01's chain — 4096 fields, each `/T` one
64 KiB string, every widget on one page — both are `d²/2` partial names: the wire's message for the
page would have been 549 898 721 281 bytes (512 GiB; the formula reproduces the 136 321 634 bytes
measured for 64 levels exactly), and `Form::of` was refused a 2 MiB allocation at a 64 MiB ceiling.

## Decision

1. **`pdf_model::view::NameLinks`** places names as links: each link once, given an index after its
   parent's, and each partial name's text once, both recognised by address — the field tree shares
   one `Arc<str>` for one `/T` — so building the table compares no names. `NameLinksReader`
   rebuilds them, refusing a parent or partial index not written before it (`UnwrittenLink`), which
   makes a cycle impossible to state.
2. **The wire's `Fields` list** is the partial names, then the links (an optional parent index and a
   partial index), then each field naming its link. A bad index is `ProtocolError::OutOfTable`.
3. **The C ABI keeps every existing call and adds four** — `quorra_field_name_link`,
   `quorra_field_links_len`, `quorra_field_link` and `quorra_field_partial` — so a caller naming
   every field rebuilds each name from the one before it. A function added is a symbol an old caller
   never looks up, so `QUORRA_ABI_VERSION` does not move (the header's own rule). `Form` holds the
   `FieldName`; `quorra_field_name`'s qualified text, and the shown text of a field with no `/TU`,
   is made on the first call for that field and kept, and the partial name is the link's own.

## Consequences

The wire's message for B01's page is 405 529 bytes (the 64 KiB partial name once and about a
hundred bytes a field) and reads back in a 1 s processor bound; `Form::of` peaks at 10.1 MB in
10 ms against the same 64 MiB bound. A caller that asks every field's `QUORRA_TEXT_QUALIFIED` still
pays the quadratic; it asked for that text. A single field's name — `Answer::Field`, an edit
command, `Event::ListOpens`, a printed field's verdict — still crosses as text, being one name.
