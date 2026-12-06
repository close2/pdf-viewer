# 4717 — A date whose zone alone is basic is restated with its colon

Session 2561. Status: **accepted**, built. Context: ISO 19005-2 section 6.6.2.3.1; `TechNote 0010`
A020; ISO/WD 8601-1 (N0038) clauses 4.2.5.1 and 4.3.3 d); ISO 16684-1 section 7.5 and its normative
reference to the W3C note on date and time formats; ADRs 1013, 4610; record 2547; the owner's
"elegant remedy first, else a stated loss".

## Context

After ADR 4610, eleven of the PDF/UA samples' archive refusals at each PDF/A-2 level were
`metadata/properties-use-known-schemas` on one value shape: `xmp:ModifyDate` written
`2025-01-15T02:23:57+0100` (the PDF Association's list techniques, one producer). `TechNote 0010`
A020 reads an XMP `Date` as ISO 8601, and ADR 1013's grammar refuses the value by name: 4.3.3 d)
keeps one expression in one format, and here the date and time are extended while the difference
from UTC is basic. Section 3.9 of `doc/pdf-a-conversion-limits.md` left removal, an authorised
loss, as the only route for a value outside its schema.

## Is the value's meaning in doubt?

No. Every element reads one way on its own: 4.2.5.1 defines the basic difference `±hhmm` as hours
then minutes, exactly as it defines the extended `±hh:mm`, and the date and the time are complete
extended forms. What is broken is the uniformity 4.3.3 d) asks of the expression, not what any
element states. So the instant is determined, and writing it with a colon between the difference's
hours and minutes states the same instant in the format its date and time already chose — which
is also the only zone spelling the XMP Specification's profile (the W3C note ISO 16684-1 cites)
writes. That is a restatement, as ADR 4610's one-item array is, not a correction a converter
invented.

## Decision

- `pdf_archive::iso_8601::zone_in_the_expressions_format` restates a value only where `read`
  refuses it as mixed, the last five characters are a sign and four digits, and the colon makes
  the whole expression an admitted extended form; it returns `None` for everything else.
- `pdf_model::xmp::restate_simple_value` finds a top-level property's simple value in either of
  section 7.5's spellings (element text or a description's attribute) and writes what a closure
  returns over it, every other byte unchanged; a value written with a reference or markup is not
  offered, and a restatement needing escapes is not written.
- `prepare_properties` tries it after the array restatement and keeps it only where the property
  is inside its schema afterwards. A row whose every misused property was restated is mechanical:
  `Rewrite::DateZoneInOneFormat` where only dates were, `OneItemArrayOrdered` where an array was
  (the corpus's eleven have both); each is counted under its own name, and the report's new
  `restated_properties` (JSON `restated_metadata_properties`) lists every restated property with
  the producer's value. The rewrite is neutral to ISO 14289.
- **Not restated**: a basic date or a basic time beside extended elements. Each would be respelled
  in more than one place, no input of either corpus writes one, and they keep the named loss.

## Fixtures

`a_date_whose_zone_alone_is_basic_is_restated_and_nothing_is_lost` (`tests/archive.rs`; veraPDF
passes its output at 2b), the grammar's own test in `iso_8601.rs`, and the editor's in `xmp.rs`.
