# 6365 — An embedded file whose data was not decoded is recorded, with its refusal

Session 2770. Status: **accepted**. Context: CLAUDE.md principle 1; ADRs 2803, 3477, 0306; review
2315 finding E07. Code: `pdf_archive`'s `table/document_level.rs` (`judge_stream`, `undecoded`).
Test: `an_embedded_file_whose_data_was_not_decoded_is_recorded`.

## Context

The row `embedded-files/embedded-file-is-itself-pdfa` (ISO 19005-2 section 6.8, ISO 19005-4
section 6.9) decodes each embedded file to judge it. It recorded a decryption that produced no
plaintext (ADR 2803) and passed every other `pdf_syntax::StreamRefusal` in silence, on the
argument that a filter this reader does not decode is a fact about the reader. So a document whose
only embedded file was a corrupt Flate stream, a `/Filter 5` or a `/Filter /NoSuchDecode` read as
passing the row, and a conversion that took the pass on trust copied the stream unjudged.

## Decision

Every refusal is recorded, with a sentence naming it (`undecoded`, an exhaustive match). ADR 2803's
argument covers all of them: no byte of the file was read, so nothing shows the condition holds,
and a validator that passes it vouches for data it never read. Most causes are the file's (corrupt
data, a chain Table 5 does not admit, an external file, a parameter its table does not admit). A
filter this reader does not decode, a bound it declined (`FilterRefusal::TooLarge`) and the
document's spent decode budget (`StreamRefusal::Cut`) are this reader's, and the sentence says so
("this validator's bound"), so the finding fails the document over what was not read and states
which side the gap is on. The decryption sentence is unchanged.

## Consequences

A document whose embedded file does not decode now fails the row where it passed. The planted
check: with the old silent arm the new test counted 0 findings for `/Filter 5`; with this one, 1
for each of the three causes.
