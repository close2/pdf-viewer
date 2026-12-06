# 4693 — A field's name crosses to a host as a link, and its text is made where it is shown

Session 2558. Status: **accepted**. Review 2496's B01; the owner's A1744; ADR 4657; ISO 32000-2
§12.7.4.2 and §14.9.3.

## Context

ADR 4657 made §12.7.4.2's fully qualified name a link to its parent's (`view::QualifiedName`) inside
`pdf-model`, and left one caller that wrote every name out as text: `form::fields`, the description
of a page's fields a host lays its controls over, whose `FormField::name` was a `FieldName` holding
a `String`. A page listing the 4096 widgets of B01's chain (each field's `/T` one indirect string of
64 KiB) therefore asked for about 4096² / 2 × 64 KiB of names again, on the path that draws a page:
the witness's child was refused a 2.6 MB allocation at its 64 MiB ceiling. `FormField::partial`, a
`String` copy of each `/T`, held another 4096 × 64 KiB.

Grouping a page's widgets by field also keyed a `BTreeMap` by the name, and two names far apart on
one chain cost the links between them to compare: with the text gone, that grouping was 0.84 s of
the witness's one second.

## Decision

1. **`FieldName::qualified` is a `QualifiedName`**, so every answer naming a field — `form::fields`,
   `field_at`, `field_name`, viewer-core's `FormField` and `Answer::Field` — carries the field tree's
   own link. `FieldName::shown` answers a `Cow<str>`: borrowed where it is `/TU`, the qualified text
   made for the call where it is not.
2. **The partial name is the link's own** (`FormField::partial()`, in `pdf-model` and viewer-core),
   not a stored copy: `/T` whole, which §12.7.4.2's "a partial name shall not contain a PERIOD
   character" makes the last component.
3. **`QualifiedName` is constructible outside `pdf-model`**: `root`, `child`, and `parse`, which
   splits a text at each PERIOD as §12.7.4.2 spells it, for a name given as text (a host's test, a
   message from another process); it compares with `str` both ways.
4. **`form::fields` groups a page's widgets by the field's place in the table**, sorted once, and
   compares no names; a script's override of `ReadOnly` or `Required` is found by comparing the
   name with the few fields a script has touched (`script_read_only_of`, `script_required_of`), so
   a page with no script makes no text at all.
5. **Text is made where a host shows a name or hands it across a boundary**: an edit command
   (`Edit::SetField` and its siblings take the text), a toolkit control's tooltip and its signal
   closures, an accessibility node, the C ABI's field entry, a format script told the field's name,
   and the confined process's wire. The wire writes a field's name as its parent's text and its own
   partial name, so the host side holds `/T` whole as the renderer read it.
6. **The per-frame comparisons hold names, not text**: viewer-ffi's `Shown::controls`, viewer-gtk's
   `Placed::key` and viewer-qt's `Placement::key`, each compared on every frame to decide whether a
   page's controls changed, are `(QualifiedName, ObjectId)`. One page's names come from one table,
   so the comparison is mostly of shared links.

## Consequences

The witness (`tests/hostile_forms.rs`,
`a_page_of_the_deep_chains_widgets_names_each_field_by_one_link`) peaks at about 12.8 MB in
0.25 s against the table's own bounds. What a host still does per control — build a toolkit
control holding the field's text for its signals, and a tooltip showing §14.9.3's name — is a
host showing the name, and on B01's chain it is the host's quadratic, as is the confined wire's
text and the C ABI's entry; each is a caller asking for text it then holds. A field whose `/T`
holds a PERIOD now answers that `/T` whole as its partial name, where the split of the text took
the part after the last PERIOD.
