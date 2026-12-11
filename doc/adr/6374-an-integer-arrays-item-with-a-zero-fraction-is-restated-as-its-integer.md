# 6374 — An Integer array's item with a zero fraction is restated as its integer

Session 2771. Status: **accepted**, built. Applies ADR 6077 to an array's item, the shape ADR 6341
left. Clauses: ISO 19005-2 section 6.6.2.3.1; the XMP Specification's `Integer`; ISO 16684-1
section 7.7's array form.

## Context

`metadata/properties-use-known-schemas` stopped two veraPDF fixtures, `6-6-2-3-1-t14-fail-c`
(PDF/A-2b) and `6-7-2-t14-fail-c` (PDF/A-1b), each converted to 2b: `tiff:BitsPerSample`, which the
EXIF for TIFF schema makes an ordered array of `Integer`, holds the items `8`, `8` and `8.0`.
ADR 6077 restates a simple value; `pdf_model::xmp` offered no editor for an item.

## What `Integer` admits, and why the item is the same integer

The specification spells an `Integer` as a decimal integer with an optional sign; `pdf-archive`'s
`integer` reads exactly that, and `8.0` is outside it. Each item of an array of `Integer` is a
value of that type, so ADR 6077's argument applies to it unchanged: a numeral whose fraction is all
zeros names the integer its digits before the point name, and writing it without the point and the
zeros states the same number. `8.5` names no integer and keeps the removal.

## Decision

- `pdf_model::xmp::restate_array_items` restates the text of each `rdf:li` of the array directly
  inside a named property, on `restate_simple_value`'s terms: a text holding a reference or markup
  is not offered, and a restatement needing an escape is not written. The editor finds the items as
  `remove_items` finds them (a `Landmark::ItemsItem` under `ItemsArray`). Both writers share one
  private `restated_spans`.
- The converter offers `same_value::in_its_types_spelling` to an array's items after it offers it
  to a simple value, and keeps the edit only where the read-back puts the property inside its
  schema. The rewrite is the existing `Mechanical` `value-in-its-types-spelling`: the item is
  restated, nothing is removed and nothing needs authorising.

## Consequences

- `an_integer_arrays_item_with_a_zero_fraction_is_restated_and_nothing_is_lost` failed first as
  `Unauthorised`; `an_array_item_is_restated_and_nothing_else_moves` pins the editor.
- Both fixtures convert to 2b unauthorised, and veraPDF passes both outputs at 2b.
- `pdf_model::xmp` gains a public function; `fuzz` is checked.
