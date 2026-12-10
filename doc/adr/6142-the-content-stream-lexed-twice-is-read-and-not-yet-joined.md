# 6142 — The content stream lexed twice is read, and not yet joined

Session 2742. Status: **accepted**.
Context: ADR 6085 (the hexadecimal walk takes the whole read's decodes, and hands this on),
ADR 1861 (the reader's operand loop), ADR 3541 (a reader's repairs logged as it is dropped).

## Context

ADR 6085 found each content stream lexed twice in a validation, about 7 % of the validator's
samples: once by `pdf-archive`'s content survey, through `pdf_model::content::reader`, and once by
`pdf-archive`'s hexadecimal walk, through `pdf_syntax::Lexer`, for ISO 19005's two rows on
§7.3.4.3's hexadecimal strings. It said that reader exposing the lexer's count would remove the
second.

## What was read

- **The survey** (`crates/pdf-archive/src/survey/pages.rs`, `survey/xobjects.rs`) reads a page
  through `ContentReader::for_page`, which pumps every part of `/Contents` through one window, and a
  form through `NestedContent`, each time a `Do` enters it, up to `MAX_FORM_DEPTH` and
  `MAX_STREAMS`. It reads tokens with `ContentReader::with_token`.
- **The walk** (`crates/pdf-archive/src/table/file_structure.rs`, `hexadecimal_spans` and
  `record_content_span`) lexes each decoded part of `/Contents` alone, once per object however many
  pages list it, and each stream the survey opened once, stepping over inline image data with
  `pdf_model::inline_image::scan` over the whole data. Its answer is one `HexadecimalStrings` per
  span, and the rows report each span.
- **The reader keeps no count.** `ContentReader::with_operand` makes a fresh `Lexer::at` for every
  token, on a whole stream and in the window alike, so a lexer's `HexadecimalStrings` lives one
  token long.

## Decision

Nothing is joined in this round, for two reasons.

**The consumer is another lane's.** Feeding the walk means the survey handing each stream's count
over, and the survey's walk is the PDF/A validator lane's in this batch (round 2741 is changing it).
A count kept by the reader with nothing reading it would be code without a caller, which principle 1
does not allow.

**The walk's answer is unchanged only under four conditions**, each a piece of the construction:

1. **Per part, not per page.** The window chains a page's parts, and the walk reports each part as
   its own span and skips a part an earlier page listed. The reader must fold its count per part,
   which means the window telling where one part ends.
2. **Read to the end, or not used.** The survey stops at its bounds and at the window's; a stream
   it did not read whole must be lexed by the walk as now, so the reader must say it reached
   the end.
3. **The same bytes stepped over.** The survey steps over inline image data through a bounded
   lookahead, the walk through one scan of the whole data; a stream where the two resume at
   different bytes must be lexed by the walk.
4. **The first reading of an object.** A form the survey enters twice is counted once.

And the reader's count is a cost on every reader, the viewer's included: a fold of a small record
per token, on the path whose time to first page is the gate. It is owed a measurement of that
number before it lands, and the walk's saving cannot pay for it, since the viewer never runs
the walk.

## Consequences

Handed on, in order: after round 2741 merges, a normal lane owning the survey and the reader takes
the four conditions above, measures the reader's fold on the viewer's time to first page and the
validator's run over ADR 6085's thirty files, and keeps it only where the first does not regress.
