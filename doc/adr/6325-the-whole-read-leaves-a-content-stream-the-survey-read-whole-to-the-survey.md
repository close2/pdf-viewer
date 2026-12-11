# 6325 — The whole read leaves a content stream the survey read whole to the survey

Session 2765. Status: **implemented**. Context: `crates/pdf-archive/src/examination.rs`
(`read_whole`), `crates/pdf-archive/src/table/file_structure.rs` (`hexadecimal_spans`,
`record_content_span`, `lexed_whole`); ADR 6085 (the whole read's decodes, kept for the walk), ADR 6221
(the survey's lexing, kept per part), ADR 6133 (a report is a function of the file), ADR 3541 (a
reader's repairs logged as it is dropped).

## The premise, read and planted

The whole read decodes every stream so that the reader's log is the whole file's. A content stream
the survey has read through its window was therefore decoded twice. Leaving the second decode out is
sound only if it logs nothing the window's reading did not.

**In general it does log more.** A whole decode (`Document::chain_over`) records
`syntax/stream-data-damaged` where a filter's output stops short, and `syntax/stream-data-undecodable`
where a filter refuses the data, both at the whole file. A window's pump records neither. The content
reader's `log_issues` leaves a damaged or undecodable part "to the decoder", and on the pumped route
the decoder is a pump that logs nothing. Planted: one page whose one Flate part is cut in half. The
survey's reading leaves `syntax/stream-data-damaged` out of the log, and a whole decode of the same
part puts it in. So the whole read's decode is what logs a damaged pumped part, and it stays.

**Over the streams the survey hands over, it logs nothing more.** `ContentReader::take_lexing` hands a
part over only where the reader read to the end and raised no issue, and any damaged or undecodable
part withholds them all. A part handed over was therefore decoded with no damage and no refusal. Its
dictionary's repairs are recorded by `stated_chain` on both routes, since `pumping` reads the chain
through it. A second decode can add one thing: once the refused-decode allowance is spent it records
that cut again, at the one site where `RepairLog` already keeps it, which changes no report.

So nothing in `pdf-syntax` changes. No clause asks two routes to log alike; ADR 3477 asks that the
log be the file's, and the whole read still decodes every part where they differ.

## Decision

`read_whole` decodes every stream except those `lexed_whole` names, which is what the survey kept of a
stream it read whole and stepped over no inline image in. The hexadecimal walk takes such a stream's
lexing and fetches neither its data nor its resources. Both use the one predicate, so the whole read
never leaves out a decode the walk then needs. A stream with an inline image is decoded and kept as
before, because the walk re-scans each image against the survey's. An encrypted document has no
lexed streams (ADR 6221), so nothing changes there.

**Nothing is moved rather than removed.** No later row at part 4 decodes a page's `/Contents`: the
six `table/graphics.rs` sites decode ICC profiles, and the exemption's `read_names` already takes the
survey's names. `table/fonts.rs` decodes a Type 3 procedure for its own row either way. One the memo
keeps was a memo hit for the whole read and stays one for that row; one it declines was decoded by
both, and now by the row alone.

## Measured

As round 2752 measured: a release probe with LTO off and sixteen codegen units, ADR 6085's thirty at
PDF/A-4, `instructions:u` pinned to one core, three runs each. **83.15 G → 80.39 G (−3.3 %)**, every
run within 0.01 %. The decoded memo's misses over the same reports went from 14 020 to 9 329. The
reports of all 4 385 files of both corpora at all six targets are byte-for-byte the same before and
after. The viewer's path is not touched: no `pdf-model` or `pdf-syntax` line changed.

`a_stream_the_survey_read_whole_is_decoded_by_neither_the_whole_read_nor_the_walk` counts no decode
after the survey (one without the skip), and one where an inline image was stepped over.
`a_damaged_part_the_survey_read_is_decoded_again_for_the_log_and_a_clean_one_is_not` is the
premise: both logs, and the population that keeps them apart.

## Handed on

The comment on `pdf_model::content::reader::log_issues` says a damaged part is logged by the decoder.
On the pumped route nothing logs it. A viewer drawing such a page logs no damage class, though the
page's own report names the damage. That is `pdf-model`'s and `pdf-syntax`'s, not this lane's.
