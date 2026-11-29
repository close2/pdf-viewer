# 4007 — A read-only field or annotation is the reader's restriction, `on` by default

Session 2360. Status: **accepted**. Context: `doc/questions/A1156` (Q1156 option 3, the owner,
2026-11-29); review 2316 finding R02; `CLAUDE.md` principle 3; ISO 32000-2 §12.7.4.1 Table 227
bit 1, §12.5.3 Table 167 bit 7. Supersedes ADR 0120's reading that Table 227's `ReadOnly` is not a
restriction.

## The decision

Table 227's bit 1 ("an interactive PDF processor shall not allow a user to change the value of the
field") and Table 167's bit 7 ("do not allow the annotation to interact with the user") are one
operation, `pdf_model::restriction::Operation::ChangeReadOnly`, word `read-only`, with all four
levels and **`on` by default**, the owner's choice: a calculated field stays out of reach until a
reader chooses otherwise. One operation for both flags because Table 167's row has a widget's bit 7
subsumed by the field's bit 1, so they are one request in two dictionaries.

- `restriction::read_only(document, view, field, annotation)` states `Restriction::FieldReadOnly`
  and `Restriction::AnnotationReadOnly` as the view state stands (a script's `readonly`, an
  import's Table 249 flags). It is not in `asserted`, for the reason `SaveCancelled` is not: the flag
  is the view state's, not the file's alone.
- `viewer_core`'s edit asks it **beside** the edit's own operation (FillInForm or Annotate), and
  `stricter` carries out the stronger verdict; where both ask, one question names both.
- `ViewState::reach_read_only` is how the host tells the view state the level is not `on`. It lifts
  the flags from `set_field`'s filter and from ADR 3413's interaction gate (hover, press, caret, the
  free-text hit test), because the interaction the flag withholds is the restriction lifted; a field
  a person may fill is one a person can click into. A state no host spoke to obeys the file, so
  every caller without a policy (scripts' tests, imports) behaves as before.
- The log entry records whether the fill went past the flag (`Done::SetField::past_read_only`), so
  an undo after the level rose replays what happened.

The C ABI carries it as `QUORRA_RESTRICTED_READ_ONLY` (11); every host's restriction menu lists it
because the rows enumerate `RestrictionPolicy::OPERATIONS`.

## Cost

A second verdict per edit to a read-only field. A reader at `off` can type over a calculated
field, which is what the reader chose. At `ask` and `warn` a read-only widget's own actions answer
a press before the fill is asked; the fill is the restriction, the press is not.
