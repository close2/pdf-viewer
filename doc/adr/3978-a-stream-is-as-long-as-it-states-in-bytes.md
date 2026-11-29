# 3978 — A stream's Length is judged on the file's bytes

Session 2352. Status: **accepted**. Context: review 2341 finding A02; ISO 19005-2 section 6.1.7.1,
ISO 19005-4 section 6.1.6.1; ISO 32000-2 §7.3.8.1.

Both clauses tie a stream's `Length` to bytes in the file: those after the LINE FEED that follows
the `stream` keyword, and before the end-of-line marker that precedes `endstream`. The row
`file-structure/stream-length-matches-the-data` compared `Length` with the data `pdf_syntax` handed
back. For viewing, the parser confirms a stated length wherever `endstream` follows it after any
whitespace. So three non-conforming shapes passed at every target: a Length that counts the
end-of-line marker, one that stops short of blanks the data ends with, and one followed by two
end-of-line markers.

The rule now reads the bytes. It finds the keyword by lexing the object's header (the same
`stream_keyword_end` the part 2 keyword rule uses), steps past the LINE FEED, alone or after a CR,
and counts `Length` bytes. What stands there must be one end-of-line marker and the keyword:
`\r\nendstream`, `\nendstream` or `\rendstream`. The parser's tolerance is unchanged; a viewer still
reads such a stream.

**A choice**: a CR that Length counts, followed by LF and `endstream`, is read as a data byte
followed by an LF marker, and not as a CR LF marker that Length has counted half of. §7.2.3 makes
CR LF one marker. But §7.3.8.1 has the stream dictionary specify "the exact number of bytes", and
for binary data the stated count is the only witness of where the data ends. `pdf_syntax::write`
writes `\nendstream` after any data, including data that ends in 0Dh. Reading that pair the other
way would fail this program's own output once in every 256 binary streams.

Where the bytes cannot be read, the old comparison still runs: the object is not at an offset the
cross-reference table gives, its dictionary runs past the header window, or no LINE FEED follows
the keyword.

**Cost**: one read of at most two bytes and one of at most eleven bytes per stream, beside the
header lexing that the part 2 keyword rule already pays at part 2 targets.

Test: `table::file_structure::tests::a_stream_length_ends_at_the_end_of_line_marker_before_endstream`.
