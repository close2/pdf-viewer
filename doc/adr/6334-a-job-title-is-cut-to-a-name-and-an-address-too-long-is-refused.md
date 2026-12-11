# 6334 — A job's title is cut to a name, and an address IPP cannot carry is refused by name

Session 2766. Status: **accepted**. Context: CLAUDE.md principle 3; RFC 8010 sections 3 and 3.2;
RFC 8011 section 5.1.3; ADRs 3911, 6277; review 2307 finding S09. Code:
`crates/viewer-host/src/print_submission.rs` (`job_name`, `Printer::at`,
`SubmissionError::TooLong`). Tests: `viewer-host` `print_submission::tests::
a_title_longer_than_a_name_is_cut_at_a_character_and_sent` and
`an_address_ipp_cannot_carry_is_refused_by_name`, both failing first.

## Context

The finding read `ipp` 8.0.0's `IppValue::to_bytes`, which writes a length `as u16`, and concluded
that a title past 65 535 octets wraps and smuggles attributes. That wrap is not reachable: `ipp`
keeps every string value in a `BoundedString` — 1023 octets for a `uri` or `text`, 255 for a
`name` — and refuses a longer one when the operation is built. RFC 8010 would bound it lower than
`u16` anyway: `value-length` is a `SIGNED-SHORT`, and section 3 says "Every integer in this
encoding MUST be encoded as a signed integer".

What the test found instead, written first: a title over 255 octets failed the whole job, and the
refusal was reported as `SubmissionError::Exchange`, "the printer did not take the job", for a
request the printer never saw. A document's `/Title` of a hundred CJK characters is 300 octets. An
address over 1023 octets was accepted by `Printer::at` and failed the same way at every request.

## Decision

The title is the job's label in the printer's queue, and RFC 8011 section 5.1.3 limits a `name`
"so that its encoded form MUST NOT exceed 255 (MAX) octets": `job_name` cuts it after the last
character that fits. An address cannot be cut, because a shorter one names another printer, so
`Printer::at` refuses one whose canonical form (the one `ipp` writes as `printer-uri`) is past 1023
octets, as `SubmissionError::TooLong { attribute, octets, most }`, before any request exists.

## Consequences

A long title prints, under a shorter label. Both bounds are `ipp`'s own constants
(`IPP_NAME_LENGTH`, `IPP_STRING_MAX_LENGTH`), so this module's limits are the encoder's, and no
value this module hands it can reach the `u16` write.
