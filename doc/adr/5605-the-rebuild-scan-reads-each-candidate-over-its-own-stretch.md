# 5605 — The rebuild scan reads each candidate over its own stretch

Session 2675. Status: **accepted** and **built**. Context: ISO 32000-2 Annex C.4 (the rebuild a
reader "may attempt"), §7.3.8.1 (a stream's data between `stream` and `endstream`), CLAUDE.md
principles 2 and 3; review 2490 finding N02; ADRs 0424, 0809, 4015, 4593. Code:
`crates/pdf-syntax/src/xref.rs` (`scan`, `scan_over`, `Stretches`),
`crates/pdf-syntax/src/parser.rs` (`EndstreamIndex`, `Parser::delimiting`),
`crates/pdf-syntax/src/document/reports.rs` (`Document::damaged_dictionaries`). Tests: `pdf-syntax`
`hostile_shapes::{streams_with_no_endstream_are_scanned_in_one_pass,
strings_open_to_the_end_are_scanned_in_one_pass,
streams_ending_at_one_keyword_do_not_each_read_past_it,
damaged_dictionaries_open_to_the_end_are_read_in_one_pass}` and
`cross_references::the_rebuild_scan_reads_an_object_past_a_header_inside_its_string`.

## Context

The rebuild scan parsed every `N G obj` candidate over the whole rest of the file before deciding
which candidates lie inside another's stream data. Each parse ran as far as its object's tokens ran,
and a hostile file makes that the end of the file for every candidate: `1 0 obj<<>>stream` repeated
with no `endstream` searched the rest of the file per candidate and copied it into the stream, and
`1 0 obj (` repeated lexed one string to the end per candidate. A megabyte of either is tens of
gigabytes read, at `Document::open`, wherever the table is absent or unreadable — which the file
chooses. `damaged_dictionaries` had the same loop.

## Decision

1. **A candidate's tokens are read up to the next candidate's start** (`Stretches`). The stretches
   do not overlap, so all of them together are the file once.
2. **An object may run past a header** — `obj` after two numbers inside a string or a comment looks
   like one — and a read that examined its stretch's end is read once more over a wider one. The
   widening is paid from an allowance of the input's length, charged with what each wider read
   examined past its stretch, so the scan reads at most about three times the file. Once it is
   spent, a candidate is answered over its own stretch. **This is a deliberate cost**: a file with
   more than a file's length of such objects loses, from a rebuild, the objects whose values hold
   what looks like a header. A rebuild is already a guess (Annex C.4 says only "may attempt"), and
   no table-described object is affected; the alternative is a quadratic launch path.
3. **A stream's data is cut over the whole file, not the stretch**, because it may hold headers of
   its own (an attached PDF, ADR 4015). Where its `endstream` is comes from one index of every
   `endstream` in the file (`EndstreamIndex`), built in one pass, each keyword kept beside the start
   of the white-space run before it, so both "the first `endstream` from here" (ADR 0424's search)
   and "does `endstream` follow this offset" are binary searches. The data is a view of the file's
   buffer (ADR 4593); a caller with only a slice pays one copy of it for the whole scan.
4. Past its data a stream candidate reads only its own stretch, so a thousand candidates whose data
   ends at one keyword do not each read what follows it.

The answers are the ones the whole-file parse gave wherever an object does not run past another
header, and wherever it does within the allowance.

## Consequences

- The scan and `damaged_dictionaries` are linear in the file's length; the four N02 shapes run in
  milliseconds where they ran past the tests' ten-second processor bound.
- The literal-string lexer still builds a string before `max_string_len` is checked; outside the
  scans a single parse of one object reads at most the file once, so that half of N02's change is
  not needed for the bound and is not taken here.
