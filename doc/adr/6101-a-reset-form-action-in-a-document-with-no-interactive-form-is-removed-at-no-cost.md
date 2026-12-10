# 6101 — A reset-form action in a document with no interactive form is removed at no cost

Session 2737. Status: **accepted**, built. Context: ISO 19005-2 section 6.5.1, ISO 19005-4 section
6.6.1; ISO 32000-2 §12.7.1, §12.7.3, §12.7.6.3 and Tables 241 and 242 (ISO 32000-1's Table 239);
ADRs 1175, 6078; round record 2734.

## Context

ADR 6078 left one candidate in `actions/no-launch-multimedia-or-form-actions`: three Isartor
sources (`isartor-6-6-1-t0{1,2,3}-fail-d`) whose one link performs a `ResetForm` and whose catalog
names no `/AcroForm`. Each converts today only with `--authorise interactive-behaviour`. The round
was asked to settle by the clause, not by assumption, whether the removal loses anything.

## What the clause says the action does

§12.7.6.3: on invocation a processor "shall reset selected interactive form fields to their
default values", setting each field's `/V` to its `/DV`. Table 241 says which: where `/Fields` is
omitted, "all fields in the document's interactive form are reset". §12.7.3 defines that form by the
interactive form dictionary the catalog's `/AcroForm` entry references. So with no such dictionary the document's form holds no field,
and an action naming none resets nothing. Removing it takes from a reader a click that changed no
value. The link stays on the page, and §12.6.2's `/Next` is promoted as before (ADR 1175).

## Decision

`actions::met_by_resetting_nothing` makes the row `Mechanical(ForbiddenActionRemoved)` where all
of these hold:

- the catalog states no `/AcroForm` (null counts as absent);
- the row's places all name objects, the set is not cut short, and each object is a `ResetForm`
  action with no `/Fields`.

The removal is the same as before, and the report still lists each removed action. **A `/Fields`
entry keeps the loss.** Table 241 lets an element be an indirect reference to a field dictionary,
and a field outside the form is not one this reading covers. A form with fields keeps it too,
because there the reset sets values.

## Consequences

Three sources moved, at 2b, 2u, 4 and 4e each. Our read-back and veraPDF pass every output. The
two veraPDF `ResetForm` fixtures hold a form with a field and keep the Ask.
`doc/pdf-a-conversion-limits.md` section 3.3 names the case.
