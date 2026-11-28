Status: complete
Given: 2026-11-28, in conversation — transcribed by the round
Owes: make pdf_transform::redact all-or-nothing by default (write no output file whenever any page is refused), adding an explicit opt-in flag for callers requesting a partial output with unmistakable report/naming so an unapplied /Redact cover cannot be mistaken for a redacted copy

> all others agreed (Q1188: Yes — all-or-nothing, no output file by default on any refused page)

Reading:
Yes. Redaction is all-or-nothing by default: if any page is refused because removal cannot be proven traceless, write no output file (keeping the non-zero exit status and report detailing the refusal) so a file holding unredacted content under an unapplied `/Redact` annotation cannot pass as a redacted copy (per A834). Provide an explicit opt-in option only for callers that deliberately request a partial result, clearly marked so it cannot be mistaken for a completed redaction.
