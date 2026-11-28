# Q1188 — Does a redaction with a refused page write a file?

Source: round 2324, the redaction completeness audit (`doc/reviews/2324-redaction-audit.md`,
finding 2324-D02). Clauses: ISO 32000-2 §12.5.6.23; `doc/questions/A834`.

## What the tree does now

`pdf_transform::redact` refuses a page by name where it cannot prove the removal leaves no trace (a
form that draws itself, a code count the interpreter does not confirm, and the other owed cases its
module comment lists). The refusal is a `Declined` in the report, beside the output, and the output
is written: the refused page keeps its content and its `/Redact` annotations as the file wrote them,
and the command exits 4. Every transform verb works this way (RFC 0002 section 4.4: "page 7 of 300
was refused" is told apart from "nothing happened").

For a redaction this produces a file that holds the covered content under an unapplied `/Redact`
annotation, which many viewers draw over the region — so the file can pass for a redacted copy while
it is a cover, the outcome A834 rules out ("If a redaction only places something over someting
else, it will lead to sensitive information exposure").

## The ask

Should a redaction be all-or-nothing: any refused page means no output file, unless the caller
explicitly asks for the partial result (and then under a name or report line that cannot be taken
for a redacted copy)?

*Recommendation: yes — no file by default, an explicit option for the partial one.* The exit status
and the report already say what was refused; what changes is that the bytes holding the covered
content are not written where the reader asked for a redacted copy.

## Meanwhile

Nothing changes until the answer; the audit's finding D02 carries the failing test a fix round
writes first.
