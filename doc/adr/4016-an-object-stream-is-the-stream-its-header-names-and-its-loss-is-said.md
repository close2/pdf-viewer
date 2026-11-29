# 4016 — An object stream is the stream its header names, and its loss is said

Session 2362. Status: **accepted**. Context: ADRs 3250, 3477, 3950; review 2326 findings F04
and F05; ISO 32000-2 §7.3.10, §7.5.7, §7.5.8.3, Table 16.

## The decision

`Document::object_stream_object` is the one place `expand_object_stream` and
`object_stream_members` read an object stream from. The object at the located offset is used only
where its header names the stream's number. Otherwise `load_by_header` asks the file's headers, as
`load` does for an ordinary object, and logs `XREF_OFFSET_SEARCHED`. A stream whose `/Type` names
another type than `ObjStm` is refused (Table 16: "shall be ObjStm for an object stream"). An absent
`/Type` is read as the entry says, because the entry is the file's statement that this is the
stream. Before this, a stale offset that pointed at another object stream handed back that
stream's members, and a number both held read the wrong copy (F04).

A compressed object whose object stream cannot be opened now logs the new class
`syntax/object-stream-unreadable` at the object, in `load`. It covers the four silent cases of F05:
the stream's entry is itself type 2, it names no location, the object there is no stream, and `/N`
is past the entry budget. It also covers a refused decode, which already logged
`STREAM_DATA_UNDECODABLE` at the stream. That one now also logs at each member asked for, which is
the consequence the earlier log did not name. The log keeps one entry per class and site, and ADR
3950's record keeps the failure from being decoded twice.

`pdf-archive` maps the class to the base standard, as it maps the other §7.5.7 classes.

The tests are `an_object_stream_entry_that_names_another_stream_is_not_followed` and
`a_compressed_object_whose_object_stream_cannot_be_opened_is_a_repair` in
`crates/pdf-syntax/tests/reader_review_2326.rs`.
