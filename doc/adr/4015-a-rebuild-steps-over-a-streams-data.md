# 4015 — A rebuild steps over a stream's data

Session 2362. Status: **accepted**. Context: ADRs 0148, 0395, 0781, 1066, 3477; review 2326
finding F01; ISO 32000-2 §7.3.8.1, §7.5.6, §C.4.

## The decision

`xref::scan` (behind `scan_for_objects` and `rebuild`) passes over every candidate `N G obj` that
starts inside the data of a stream it accepted. §7.3.8.1:

> A stream shall consist of a dictionary followed by zero or more bytes bracketed between the
> keywords stream (followed by newline) and endstream

so a header inside them is the stream's bytes and no object of the file. Before this, every
candidate that parsed was an object and the last of a number won, so an uncompressed PDF attached
as an embedded file, placed after its host's objects and reusing their numbers, replaced the
host's catalog and page tree in a rebuilt table. ADR 1066 named the hazard for the FDF writer.
`find_trailer_by_scan` passes over a `trailer` inside the same extents; the cross-reference stream
and catalog searches already read only the table's objects.

## Which extent

- A direct `/Length` that `endstream` confirms: the parser's own reading.
- An indirect `/Length` (§7.3.8.2's normal case): the value of the last candidate bearing the
  number it names, taken only where `endstream` follows the stated end. This needs a second pass,
  because the length object is usually written after its stream.
- Otherwise the parser's search for the first `endstream`, which ends no later than the data.
- A stream with no `endstream` after it steps over nothing: data running to the end of the file
  is damage, and believing it would hide every object after it.

## The cost

One retained record per parsed candidate during a rebuild or a header scan, and one map of the
integer-valued candidates. No new repair class: the table is still `XREF_REBUILT`, and what changed
is which bytes are objects. `damaged_dictionaries` still reads every header, because it answers
only for a number `get` found nothing for.

The test is `crates/pdf-syntax/tests/reader_review_2326.rs`,
`a_rebuild_does_not_take_objects_from_inside_a_stream`, in four shapes.
