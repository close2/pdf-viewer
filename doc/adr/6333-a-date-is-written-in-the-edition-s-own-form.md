# 6333 — A date is written in the edition's own form, and its quotation is the clause's

Session 2766. Status: **accepted**. Context: CLAUDE.md principle 5 ("quotation marks mean
verbatim"); ISO 32000-2 §7.9.4 and its NOTEs 2 and 3; `pdf-association/pdf-issues` issue 636;
ADR 1160; review 2311 finding D01. Code: `crates/pdf-model/src/attachment/filing.rs` (`pdf_date`),
`crates/viewer-host/src/modification.rs` (module comment). Tests: `pdf-model`
`saving::a_host_that_says_what_time_it_is_gets_the_modification_date_written`, `pdf-transform`
`writer::a_date_given_is_written_in_the_clauses_form_and_read_back`, `viewer-ffi`
`session::tests` (the `/M` stamp).

## Context

The date test quoted §7.9.4 as "the value of either the hour or the minute after Z shall be 0".
No held text has that sentence: not ISO 32000-2 (checked in `doc/md/` and with `pdftotext` on the
PDF), not ISO 32000-1, not the errata site, issues or comments. What §7.9.4 does say is that the
offset's `HH` and `mm` are each "the absolute value of the offset from UT", and NOTE 3: "The letter
Z can optionally be followed by hour and minute offsets, which are zero in this case." So
`Z00'00` stands, on the clause's real words.

The same comment gave the grammar as `D:YYYYMMDDHHmmSSOHH'mm'`, and the writer wrote that final
apostrophe. ISO 32000-2 prints `(D:YYYYMMDDHHmmSSOHH'mm)`; NOTE 2 says "PDF versions up to and
including 1.7 defined a date string to include a terminating apostrophe" and asks processors to
accept that older form, which is a reader's tolerance (`pdf_syntax::Date::parse` has it), not a
writer's licence. ISO 32000-1:2008 has no terminating apostrophe either. Issue 636 asked whether a
writer should add one for readers that want it, and the working group closed it as not planned:
"The spec is clear".

## Decision

`pdf_date` writes `D:YYYYMMDDHHmmSSOHH'mm` with every field, `Z00'00` for UT and `±HH'mm`
otherwise, with no terminating apostrophe. Every test that pinned the old string now pins this one,
and the comments quote the clause's sentences. The §7.9.4 ledger row names the writer and its test.

## Consequences

Annotation `/M` dates, embedded files' `/CreationDate` and `/ModDate`, and `quorra`'s trace line
lose one byte. A reader that requires the PDF 1.x apostrophe misreads these dates; that reader is
the one issue 636 names, and matching it is what principle 5 rules out.
