# 6077 — An integer or a truth value outside its type's spelling is restated where it names one value

Session 2734. Status: **accepted**, built. Context: ISO 19005-2 section 6.6.2.3.1; the September
2005 XMP Specification's `Integer` and `Boolean`; `TechNote 0010` A020; ADRs 4610, 4717, 4813,
6029; round record 2728.

## Context

After ADR 6029, its third shape of `metadata/properties-use-known-schemas` was a value
outside its lexical type: an integer written `8.0` or `256/1`, a truth value written `false`. All
are veraPDF fixtures, which convert today only with `--authorise metadata-property`, the property
removed. The round was asked to restate where the type's value space makes the two the same value.

## Is the value in doubt?

- **A decimal numeral whose fraction is all zeros** (`8.0`, `+2.0`, `-150.0`, `48000.0`) names an
  integer: the same number its digits before the point name. The specification spells an
  `Integer` as a decimal integer with an optional sign, so the numeral without its point and
  zeros states the same number in the type's spelling. The sign is the producer's and stays.
- **`True` or `False` in other letter case** (`false`, `FALSE`, `true`) names the value its word
  does. The type has two values, whose names differ in more than case, so no other value could be
  meant: ADR 4813's argument for a closed choice (`pdfaProperty:category`), here applied to the
  type with the fewest values.

## Decision

`prepare::same_value::in_its_types_spelling` offers exactly those two restatements to every simple
value of a misused property, through `pdf_model::xmp::restate_simple_value`, after the array and
date restatements, and the converter keeps one only where the read-back puts the property inside
its schema. A row whose every misused property was restated is
`Decision::Mechanical(Rewrite::ValueInItsTypesSpelling)` (report name
`value-in-its-types-spelling`), named last after the array and date rewrites; the report's
`restated_metadata_properties` keeps the producer's spelling.

**Not restated, and the loss stands:**

- a numeral with a non-zero fraction (`2.3`, `0.5`, `4989.5`): it names no integer, and rounding
  would state a number the producer did not;
- a quotient (`256/1`, `12/4`, `2/1` for a `Real`): `/` is the notation of the specification's
  `Rational`, which A020 judges as any string. Reading it as a number applies a type the property
  does not have, through a notation no held clause fixes;
- text around a number (`value: 3`, `256 mm`, `Pos - 1`): it is text.

## Consequences

- The test `an_integer_with_a_zero_fraction_and_a_truth_value_in_other_case_are_restated_and_nothing_is_lost`
  failed first, with the restatement disabled, as `Unauthorised`.
- Sources moved from refused to written, unauthorised: 49 veraPDF fixtures at their part 2 target.
  Each output passes this tree's validator (the converter's read-back) and veraPDF at its level.
- The rewrite is neutral to ISO 14289, as the date restatement is.
