# 6871 — A filter named in an object that does not parse, reported on its own row

Session 2833. Status: **accepted**. Context: ADRs 2679, 2689 (a stream no reader decodes), 3477 and
3506 (the reader's repairs and the rows that read them), 6853 (which found the question). Clauses:
ISO 19005-2 sections 5.1 and 6.1.7.2, ISO 19005-4 section 6.1.6.2 (paraphrased, ADR 0187); ISO
32000-2 §7.3.7, §7.3.10, §7.4. Code: `crates/pdf-archive/src/table/file_structure.rs`
(`stream_filters_are_standard`, `filters_the_bytes_name`), `crates/pdf-archive-convert/src/undecodable.rs`
(`UNPARSED_NOT_DECIDED`). Tests: one unit test in `file_structure.rs`, one in
`tests/archive/undecodable_streams.rs`.

## Context

`UnknownFilter-PageContentStream.pdf` names `/XXXDecode` in its page's content stream, yet its
reports listed no `stream-filters-are-standard` place. The stream's dictionary closes with one `>`
where §7.3.7 asks for `>>`. The reader logs `syntax/delimiter-unmatched`, `syntax/key-not-a-name`
and `syntax/object-unparsable`, and reads the object as §7.3.10's null. So no row that reads objects
sees a stream there, and the filter reached only section 5.1, through the repair log.

## Decision

1. **The filter row reads the bytes of every object the log records as unparsable**, token by token
   from its offset to its `stream` keyword, as section 6.1.7.1's rows read the stream keywords, and
   reports a `/Filter` name outside Table 6 against the object, named. A standard filter is not
   reported.
2. **The converter refuses such an object on that row, saying why**: with no dictionary read there
   is no role (ADR 2689) to write it absent in. The old sentence listed roles the object was never
   tested for.

## Consequences

The file's verdict gains the filter row; at 2b it was refused by its `%PDF-3.3` header already, and
at 4, where it was written with the page's content dropped as null, it is now refused on the filter
row. Sections 5.1's repairs are unchanged.
