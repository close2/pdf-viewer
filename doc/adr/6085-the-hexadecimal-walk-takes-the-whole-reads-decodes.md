# 6085 — The hexadecimal walk takes the whole read's decodes

Session 2735. Status: **implemented**. Context: `crates/pdf-archive/src/examination.rs`
(`read_whole`, `take_syntax_data`), `crates/pdf-archive/src/repairs.rs` (`decode_every_stream`),
`crates/pdf-archive/src/table/file_structure.rs` (`hexadecimal_spans`); ADR 3477, ADR 3565, ADR
6038; principle 2's rule that an optimisation carries its measurement.

## The three stages, measured

Over round 2726's thirty dearest files at PDF/A-4, instructions retired (`perf stat -e
instructions:u`) by a temporary probe that ran the stages in a report's order, and a `perf record`
call graph of the same run for where each one goes:

| stage | before | after | where it goes |
|---|---|---|---|
| opening and the object population | 6.10 G | 6.10 G | — |
| the content survey | 27.67 G | 27.67 G | its walk; a windowed decode of each content stream, under a tenth; lexing, a quarter |
| the whole read (`file-structure/no-encryption`) | 14.22 G | 14.29 G | `flate` of every stream, four fifths; loading every font, the rest |
| the hexadecimal walk | 12.84 G | 8.75 G | a second decode of each object and content stream, two fifths; lexing |

**The whole read is the floor.** It decodes every stream once, which is what reading the file for
the reader's log means, and nothing before it decodes a stream whole.

**The hexadecimal walk was a duplicate.** It decoded again the streams the whole read had just
decoded, and `pdf_syntax`'s memo keeps no decode past its four-mebibyte budget, so on large files the
filters ran twice. The whole read now keeps the decoded data of the streams the walk lexes — each
page's `/Contents`, the streams the survey opened, the streams whose dictionary says `/ObjStm` —
and the walk takes it. The rest of the walk's cost is lexing, and lexing is a duplicate too, but
of reads made outside this crate (below).

## Decision, and the construction refused first

The first construction moved the walk into the whole read, so its lexing ran beside each decode.
It changed `conformance/adheres-to-the-base-standard` at the first target on one file of the
4 385: that row reads the log as soon as the whole read ends, and the walk's own lookups now ran
before that moment. `pdf_syntax`'s log keeps a bounded number of sites a class, so *when* a read
logs decides which sites are kept. The construction taken leaves the walk where it was and only
hands it data: what the whole read keeps is found without resolving anything, and a stream it did
not keep is decoded by the walk as before. The reports of all 4 385 files at all six targets are
byte-for-byte the same before and after.

## Cost

The kept decodes are held from the whole read until the walk takes them. Over the thirty, the
highest resident set is unchanged (355.7 MB before, 354.2 MB after); one file rose by 43 MiB.

## Handed on (`pdf-syntax` and `pdf-model`; not this lane's)

- The survey lexes each content stream through `pdf_model`'s reader, and the walk lexes it again
  with `pdf_syntax::Lexer` for `HexadecimalStrings`: about 7 % of the samples. That reader
  exposing the lexer's count would remove it.
- `pdf_syntax::lexer::fixed_format_number` was about 4 % of the samples in each lexing pass.
- The survey decodes each content stream through a window, and the whole read decodes it whole:
  about 2.5 % of the samples. Sharing it needs the window to log what a whole decode logs.
- A row that reads the log reads what earlier reads happened to log, and the bounded log keeps
  sites in arrival order, so a reordering anywhere can change a report.

## Consequences

`the_hexadecimal_walk_decodes_no_stream_the_whole_read_decoded` decodes a content stream past the
memo's budget and counts the memo's misses: one. With nothing kept it counts two.
