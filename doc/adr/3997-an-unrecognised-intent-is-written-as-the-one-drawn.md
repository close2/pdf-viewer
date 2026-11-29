# 3997 — An unrecognised rendering intent is written as the one this reader draws

Session 2357. Status: **accepted**. Context: the owner's answer A1176 ("fixing undefined `ri` via
`RelativeColorimetric` under `content-as-drawn` first as the cleaner remedy"); ADRs 2638, 3558,
3735; ISO 32000-2 §8.6.5.8; ISO 19005-2 section 6.2.6.

ISO 32000-2 §8.6.5.8 settles what a processor does with an `ri` operand it does not recognise:

> If a PDF processor does not recognise the specified name, it shall use the RelativeColorimetric
> intent by default.

So where the profile grants `content-as-drawn`, `as_drawn` writes such an operand as
`/RelativeColorimetric`, the operand alone, in the producer's stream. The place is proved like an
operator written out (ADR 3558): the page is drawn both ways and must give the same display list
and text, which it does because `pdf_model`'s `Intent::read` already reads the unknown name as
`Relative`. The decision is `content-as-drawn` with `RunWrittenAsDrawn`, asked before the
photograph, and `fenced::pages` then holds no page for the row. An `ri` given more than one operand,
or in a stream the write could not read, is left, and the page keeps the photograph's answer.

It is a loss, as the runs are: the producer's name is gone, though nothing a reader computes
changes. Each written operand is a `WrittenRun` (the name as written, the intent in its place), so
the report, `xmpMM:History` and the statement page name it as the runs are named.

Tests: `content_stream_photographs`'s
`an_unknown_intent_is_written_as_relative_colorimetric_and_the_page_stays_text`.
