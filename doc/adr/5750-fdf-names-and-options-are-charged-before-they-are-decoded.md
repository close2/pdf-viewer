# 5750 — FDF field names and options are charged to one text allowance before they are decoded

Session 2693. Status: **accepted** and **built**. Context: ISO 32000-2 §12.7.4.2, §12.7.8.3.1
(Table 249's `/T` and `/Opt`), CLAUDE.md principle 3; review 2496 finding B04, review 2498's R03.
Code: `crates/pdf-model/src/forms_data.rs` (`MAX_TEXT_BYTES`, `charge_text`, `read_one_field`,
`options`), `crates/pdf-model/src/repair.rs` (`FDF_TEXT_BYTES`).
Test: `pdf-model` `forms_suite` `hostile_forms::options_naming_one_long_string_are_charged_before_they_are_decoded`.

## Context

The FDF reader decoded every `/Opt` element and every `/T` to an owned `String`. An element may be
a reference, so one 1 MiB string named 100 000 times was 100 GiB for one field; each level's
qualified name copied its parent's, so long partial names down a chain multiplied too.

## Decision

1. **One allowance of 16 MiB per outermost file (`model/fdf-text-bytes`)**, in the file's
   `Budget` beside ADR 5749's. A partial name and an option are charged their stored bytes
   *before* the decode, so a refused string costs nothing; a qualified name is charged twice its
   length before it is formed, once for the field that keeps it and once for the prefix carried
   down. A nameless node hands its parent's prefix down as a borrow and copies nothing.
2. **Its own class rather than ADR 4455's `model/displayed-text-bytes`**: that one counts stored
   bytes of strings decoded for display, and this one also counts formed names, which are copies
   the reader makes, so one sentence would be false of the other.
3. **Past the allowance**, a field whose name is not decoded is not listed (it could match no
   target field) and an option is read as empty so the others keep their places; the cut is
   named on `owed` and recorded once.
