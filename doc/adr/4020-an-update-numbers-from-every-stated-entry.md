# 4020 — An update numbers from every stated entry, not from the trailer's /Size

Session 2371. Status: **accepted**. Context: review 2363 finding W01; ADRs 2346, 2362; ISO 32000-2
§7.5.5 Table 15, §7.5.6, §7.5.8.

## The decision

`pdf_syntax::write`'s incremental update takes the section's `/Size`, and a cross-reference stream's
own object number, from `XrefTable::next_object_number` — the larger of the trailer's `/Size` and one
past the highest number any section states — raised by the update's own numbers, rather than from
the trailer's `/Size` alone.

## Why

Table 15's `/Size` "shall be 1 greater than the highest object number defined in the PDF file", and
files state less: review 2363 reproduced a stream-form file with `/Index [0 10]` under `/Size 7`, where
the update wrote its cross-reference stream as object 8, the page's font, and the newest section then
named the stream where the font was. The reader already files entries above `/Size`, and every other
writer of a new number in the tree asks `next_object_number` (ADR 2362); the update writer was the one
left asking the trailer. A classic table's new `/Size` understated the same way.

## The test

`crates/pdf-syntax/tests/update_numbering.rs`: the review's stream file (stream number at least 10,
`/Size` at least 11, object 8 still the font) and the same objects under a table (`/Size` at least 10).
Both failed before the change.
