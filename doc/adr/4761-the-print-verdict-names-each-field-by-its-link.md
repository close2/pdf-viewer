# 4761 — The print verdict names each field by its link, and makes its text where a verdict is shown

Session 2569. Status: **accepted**. Review 2496's B01; the owner's A1744; ADRs 4340, 4428, 4693,
4741; RFC 0017 §0; ISO 32000-2 §12.7.4.2.

## Context

ADR 4340's first check (`pdf_model::printed::check`) reads every printed field holding a value
against what its widget's appearance put on the page, and each `FieldOnPaper` named its field by
§12.7.4.2's fully qualified name written out as a `String`. On B01's chain (4096 fields, each `/T`
one 64 KiB string) that is `d²/2` partial names before anything is printed: the witness's child,
counted, was refused a 2 MiB allocation at its 64 MiB ceiling. The confined process carried the
same text across its pipe, one name after another.

RFC 0017 §0 is the owner's "never omit": the verdict must still name every field it checked.

## Decision

1. **`FieldOnPaper::field` is a `NameOnPaper`**: the field tree's `QualifiedName` and a `OnceLock`
   for its text. `link()` names the field without text; `Display` writes the text into whatever is
   being formatted, which is where `FieldOnPaper::sentence` puts it, the sentence a job says.
2. **It reads as a `&str`** (`Deref`), making the text on the first such read and keeping it. That
   is for one caller: `print-windows`'s read-back (`job::steps::text_lost`, ADR 4428) hands
   `&field.field` to `print_job::check::FieldText::name`, and both crates belonged to another round
   this session. A caller that reads names as text pays for the names it reads, as it did.
3. **The wire carries the verdicts' names as ADR 4741's table of links** (`panels::encode_name_links`,
   shared with the page's fields), so the host side holds each name as a link as well.

## Consequences

The witness (`tests/hostile_forms.rs`,
`the_print_verdict_names_each_field_of_the_deep_chain_by_one_link`) checks all 4096 fields, names
each one by a link whose length joins every level above it, writes none of them out, and peaks at
about 13.6 MB in 0.16 s under the table's own bounds. A verdict that is shown — a loss, or a clipped
field — writes its one name, which on B01 is the whole chain's text per field shown, and that is a
person being told what the file holds. The Windows read-back still writes out every text field's
name it compares; `FieldText::name` taking `&QualifiedName` and `TextLost` making the text for a
lost field only is the change left for `print-job` and `print-windows`.
