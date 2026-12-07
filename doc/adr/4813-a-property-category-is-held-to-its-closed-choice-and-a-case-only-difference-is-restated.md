# 4813 — A property's category is held to its closed choice, and a difference of letter case alone is restated

Session 2576. Status: **accepted**, built in `pdf-archive` (`table/metadata.rs`, `ValueType::closed`,
`closed_choice_fault`, `ContainerField::restated`), `pdf-model` (`xmp::restate_field_values`) and
`pdf-transform` (`archive/prepare/metadata.rs`, `Rewrite::ExtensionSchemaSpellings`). Context: ISO
19005-2 sections 6.6.2.2, 6.6.2.3.2 and 6.6.2.3.3 (Tables 2 to 6); ISO 16684-1 sections 6.2, 7.5 and
7.6; the XMP Specification (September 2005, ADR 1991); ADRs 1087, 2131, 4717; record 2571.

## Context

Record 2571 converted the PDF/UA-2 samples and veraPDF failed four outputs (two files at 2b and 2u)
on ISO 19005-2 section 6.6.2.3.3, where each extension schema description states
`pdfaProperty:category="Internal"`. Our validator passed them: the container row checked that every
field of the four tables is present and spelled with its required prefix, and read no value.

## The clause

Of the four tables' fields, exactly one is typed a *closed* choice: Table 4's
`pdfaProperty:category`, whose explanation lists its two values, internal and external, in those
letters. `pdfaProperty:valueType` and `pdfaField:valueType` are *open* choices, and the other fields
are Text or URI. A closed choice admits the values its vocabulary lists and no other — the XMP
Specification's own meaning of the type — and XMP text compares case-sensitively. So `Internal` is
not a value the table admits.

## Decision

1. **The check is the container row's**, `metadata/extension-schema-container-fields`, because it is
   one of the four tables' statements about a field of their own; a separate row would report the
   same description under two requirements. `ValueType::closed` lists each closed field with its
   values (only Table 4's carries one), and a present field stating anything else is a finding:
   another word, an empty text, an array or a structure.
2. **Where one value is meant, it is restated.** Table 4's two values differ in more than letter
   case, so a category equal to one of them with ASCII case set aside names that value and no
   other. The fault carries the value it names (`ContainerField::restated`), and the converter
   writes that value over exactly those texts, in either of ISO 16684-1 section 7.6's spellings of
   a structure's field — an element whose text is the value, or an attribute of the array item —
   with `pdf_model::xmp::restate_field_values`, which finds a field by namespace and local name at
   any depth. Nothing the producer chose moves: the category is the producer's, written in the
   letters the table fixes. It is the same kind of edit as ADR 1087's prefix (a file saying the
   right thing in the wrong letters), so it is the same mechanical rewrite, renamed from
   `extension-schema-prefixes` to `extension-schema-spellings` so that its name covers both.
3. **Where no value is meant, the description is incomplete.** A category naming neither value is
   a category the file does not carry, so `incomplete_schema_descriptions` counts the description,
   and the container's discard answers it at `metadata-property` (ADR 2131), exactly as a category
   left out is answered. The comparison is of the value as this tree's reader reads it, which
   takes an element's text without the XML white space around it; no other difference is guessed.

## Evidence

The veraPDF corpus's twenty 6.6.2.3.3 files state `internal` or `external` exactly, so no verdict
there moves. The four PDF/UA-2 samples' outputs are re-read in record 2576.

## Rejected

- **A row of its own**: the description would be reported twice, once for a field and once for its
  value, and the converter's one reading of a container (`extension_container_fields`) would split.
- **Restating any value to a default** (`external` for anything unrecognised): that is choosing a
  category nobody stated.
