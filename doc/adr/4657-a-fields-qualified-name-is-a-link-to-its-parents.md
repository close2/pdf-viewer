# 4657 — A field's qualified name is a link to its parent's, so a deep tree costs what the file holds

Session 2553. Status: **accepted**. Review 2496's B01; the owner's A1744 (option 2); ADR 2448, ADR
4458; ISO 32000-2 §12.7.4.1 and §12.7.4.2.

## Context

ISO 32000-2 §12.7.4.2 defines a field's name by its parent's:

> For a field that is the child of another field, the fully qualified name shall be formed by
> appending the child field's partial name to the parent's fully qualified name, separated by a
> PERIOD (2Eh)

`view::field_tree` wrote that name out as text for every field and kept one copy per widget in a
`BTreeMap<String, Vec<ObjectId>>`. A `/T` may be an indirect string, so one 64 KiB string can name
every level of a chain: at depth `d` a widget's name is `d` copies of it, and a chain of 4096 such
fields, a file of about 300 KB, asks for about 4096² / 2 × 64 KiB, half a tebibyte (B01). The
review offered a bound on a name's bytes or a name kept as a parent link. The owner chose the link
and no numeric allowance on the field tree (A1744): §12.7.4.1's "shall not limit the range of
inheritance" stands as ADR 2448 read it, and the walk's visited set already bounds it by the file's
objects.

## Decision

1. **`view::QualifiedName` is a link**: the parent's `QualifiedName`, if any, and this field's
   partial name as an `Arc<str>`, with the depth and the joined length. Cloning is a reference
   count. `Display` writes the text; `eq_text`, `cmp_text`, `is_below` and `is_or_is_below`
   compare with a text without making one. `FieldName` was taken (§14.9.3's pair of names), hence
   the type's name. Dropping a chain unlinks it in a loop, so a deep name costs no recursion.
2. **The order is the joined text's, byte by byte**, exactly the `BTreeMap<String>` order every
   consumer iterated in. Two names climb to the nearest link they share by pointer and compare only
   the bytes below it, so a parent and its child, or two siblings, compare in a few steps at any
   depth; names that join to the same text from different links (a partial holding a PERIOD) are
   equal and share one entry, as two equal strings did.
3. **`view::FieldTable` replaces the map**: entries sorted once and merged, `get(&str)` by binary
   search on the text, `widgets_of(&QualifiedName)`, `field_of(widget)`, `below(&str)` (one run of
   the table, which is what `AFSimple_Calculate`'s list reads), `iter`, `keys`, `values`, `Index`,
   and `FromIterator<(String, Vec<ObjectId>)>` for a caller holding names and no tree.
4. **A `/T` string is decoded once per walk**, keyed by where the document holds its bytes; the
   entry holds the `Arc<[u8]>`, so the address names those bytes while it is used. The document's
   object cache returns the same `Arc` for one indirect string, so the chain's one string is one
   decoded text.
5. **Text is made where a caller needs text**: a host's control, a script's event, an export, a
   submission, an XFA hand-off, a report. The find-a-widget scans became `view::field_of_widget` (an
   index kept beside the document, ADR 4458) or `FieldTable::field_of` where the caller holds a
   narrower table; viewer-core's own copy of the scan is gone. The script realm's "names told" set
   keeps `QualifiedName`s, so telling costs no copy of a name.

## Consequences

The witness (`tests/hostile_forms.rs`, `a_deep_chain_of_long_partial_names_is_one_link_per_field`)
peaks at about 7.8 MB and 0.11 s of processor time; before, its child was refused an allocation at
the 64 MiB ceiling around depth 41. What remains quadratic is where a caller asks for the text of
every name of such a chain: a page laying a control over each of 4096 widgets (`form::fields`,
whose `FormField::name` is a `String`), a script realm told every field, an export. Each is a
caller asking for text it then holds. `form::fields` is the one on the path that draws a page, and
moving `FormField`'s name to a `QualifiedName` is a change to every host, left to its own round.
A public type changed (`widgets_by_field_name`, `widgets_on_page_by_field_name`,
`field_of_widget`, `forms_data::match_to_document`), so every consumer reads the new one.
