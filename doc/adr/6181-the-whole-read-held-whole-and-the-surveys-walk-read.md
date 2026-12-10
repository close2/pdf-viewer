# 6181 — The whole read held whole, and the survey's walk read

Session 2747. Status: **implemented**. Context: `crates/pdf-archive/src/whole_read.rs`,
`crates/pdf-archive/src/examination.rs` (`read_whole`), `crates/pdf-archive/src/survey.rs`,
`crates/pdf-archive/src/reach.rs` (`read_names`, `holds_a_stream`); ADR 6133, ADR 6085, ADR 6142.

## 1. The whole read is held by a test

ADR 6133 made a report a function of the file by making `read_whole` read what two later rows
read, and said nothing kept that true for a row written later. `whole_read` keeps it: on a fresh
document the whole read runs alone and the log is kept, then every row each target binds is judged
one at a time through the same private `judge` a report uses (the exemption's walk and second
predicate where a report would take them), and a row after which the log holds a repair, a cut or
a count past the kept sites that the whole read had not logged is named, with its target and
classes. A unit test rather than one under `tests/`, because it judges through `judge` and a
public door made for a test would be API nothing else calls.

- **Shown failing**: a planted row decoding the document information dictionary's `/Title` (a
  read the whole read does not make) is named, at the first target, with
  `syntax/text-string-undecodable`, and only there.
- **Passing on this base**: the planted fixture, every PDF under `crates/*/tests` (always run), one
  file in sixteen of both corpora (275 files, ignored by default, a stage of the round's gates),
  and once the whole of both: 4 385 files, six targets, every row, nothing past the whole read.

## 2. The content survey's walk: its own work, and what duplicates it

Over ADR 6085's thirty dearest at part 4, a probe that ran the stages in a report's order,
`perf stat -e instructions:u,cycles:u` pinned to one core: the survey is 27.78 G instructions
(34.02 G with it, 6.25 G for opening and the object population). Its samples, from a `perf
record` call graph of the same run:

| inside the survey | share | whose |
|---|---|---|
| lexing (`next_content_token`, the grammar, the lookahead) | about a third | `pdf_model`'s reader; the hexadecimal walk and the exemption lex the same streams again |
| the walk's own dispatch of each token and operator | a fifth | its own |
| the windowed decode of each content stream | an eighth | `pdf_model`'s window; the whole read decodes the same streams whole |
| the text each font shows, kept per string (`note_shown`) | a tenth | its own (section 6.2.11's `ToUnicode` rows read it) |
| resource look-ups, keyword dispatch | under a tenth | its own |

**Nothing in the survey is a duplicate that `pdf-archive` alone can share.** The two duplicates
are the decode and the lexing, and both are shared only through `pdf_model`'s reader, under ADR
6142's four conditions. The two candidates inside the crate were measured and refused:

- **A form walked again on another page.** The walk keys a visit by page (ADR 4111), so a form
  two pages draw is read twice. Over the thirty: 224 of 6 474 opened streams. Not worth a replay
  of observations that name a page.
- **The exemption reading a stream once per owner.** `reach`'s `read_names` decodes and lexes
  every content stream for its names (7.5 % of a part-4 report over the thirty, 94.30 G
  instructions in all; decode 3.3 %, lexing 3.9 %), once for every owner and every page's lender
  that reaches it. A memo by object is exact, and it cost +0.07 % instructions over the thirty:
  there each stream is read once, so its cost is the decode and lexing the whole read and the
  hexadecimal walk also do, which is the same `pdf_model` join again. Not taken.

## 3. An array that names itself

Reading the exemption found `read_names` and `holds_a_stream` following an array's items into
further arrays with no bound, so a page whose `/Contents` names `4 0 obj [4 0 R]` aborted the
validator on a stack overflow (shown by `a_contents_array_that_names_itself_ends_the_exemptions_reading`,
which aborted before). ISO 32000-2 §7.7.3.3 makes `/Contents` "either a single stream or an array
of streams", and `pdf_model`'s page reader reads an item that is not a stream as no stream. Both
functions now read an array's items as streams and nothing deeper. The reports of all 4 385 files of
both corpora at all six targets are the same before and after: no file there nests an array in
`/Contents`.

## Consequences

The next step on the survey's cost is ADR 6142's, and its consumer list is now three: the
hexadecimal walk, the exemption's names, and the whole read's decode. A reader that hands each
stream's decoded data and its token facts to all three removes about a third of the survey's
duplicate work and most of the other two; it is `pdf_model`'s and a normal lane's.
