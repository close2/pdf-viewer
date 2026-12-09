# 5606 — The embedded-file pass reads each offset once, and no stream's data

Session 2675. Status: **accepted** and **built**. Context: ISO 32000-2 §7.6.2 Table 20 (`/EFF`),
§7.11.3 Table 43 (`/EF`, `/RF`), CLAUDE.md principles 2 and 3; review 2490 finding N04; ADRs 3234,
3241. Code: `crates/pdf-syntax/src/document/encryption.rs` (`scan_embedded_file_streams`,
`plain_object`), `crates/pdf-syntax/src/document/parsing.rs` (`parse_plain_dictionary_at`),
`crates/pdf-syntax/src/parser.rs` (`Parser::parse_indirect_object_short_of_data`). Test:
`pdf-syntax` `encryption::the_embedded_file_pass_reads_one_offset_once_and_no_stream_data`.

## Context

ADR 3234's pass, which finds the streams a file specification's `/EF` or `/RF` names, parsed the
object at every cross-reference entry, each in full. One cross-reference stream of a few kilobytes
can state 2^23 entries at one offset, and the object there may be a stream of megabytes with an
indirect `/Length`, so each entry searched those megabytes for `endstream` — before page one's
content stream, which is the untyped stream that asks the pass where `/EFF` departs from `/StmF`.

## Decision

1. **Each offset is read once.** The object at an offset is the one the table names there: it is
   taken where the entry for its own number is that offset, which is the old per-entry check
   (`found.number == number`) asked once per offset rather than once per entry.
2. **A stream is read only as far as its `stream` keyword.** Everything the pass reads — file
   specifications, their `/EF` dictionaries, `/RF`'s arrays — is a dictionary or an array, and a
   stream was already passed over as neither; so the parser stops at the keyword of an indirect
   object's stream and answers `None`, its data neither searched for nor held. Members of object
   streams are read as before.

## Consequences

- The pass costs one parse per distinct offset, each short of any stream's data. The N04 fixture
  (2^20 entries at one stream of a mebibyte) runs in under two seconds where it ran past the ten-
  second processor bound.
- Repairs the stream half of a parse would note are recorded when the stream is read, not by this
  pass.
