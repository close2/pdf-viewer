# 3961 — A redaction with a refused page writes nothing unless a partial output is asked for

Session 2348. Status: **accepted**. Context: ADRs 3945, 1162; review 2324 finding D02;
ISO 32000-2 §12.5.6.23; `doc/questions/A834`, `doc/questions/A1188`.

## The decision

`pdf_transform::redact` is all-or-nothing by default. When the walk refuses any page, because
removal from it cannot be shown to leave no trace, no output reaches the sink. The report keeps
one `Declined` per refused page with its reason. It adds one more `Declined` with no page, subject
`§12.5.6.23 redaction output`, which says that no file was written and why. The exit status is
RFC 0002's 4, refused.

`RedactPlan::on_refusal` carries the opt-in, and the CLI's `redact --partial-output` sets it.
`OnRefusal::WritePartial` writes the pages the walk could redact and each refused page as the
source had it, its `/Redact` annotations still in place. Two things make that file unmistakable:

- its name carries `NOT-FULLY-REDACTED` before the extension of the last path component
  (`out.pdf` becomes `out.NOT-FULLY-REDACTED.pdf`), so a directory listing already tells it apart;
- a warning in the report names the file, says it is NOT a redacted copy, and lists the pages
  whose covers were not applied.

## Why

A file that holds one page's covered content as its producer wrote it, under a `/Redact`
annotation that was not applied, can pass for a redacted copy: §12.5.6.23's "remove all traces of
the specified content" is then not met for that page, and A834 reads the clause as removal, never
cover. A1188 is the owner's answer to that case. A partial file still has a use, for example a
reader who will redact the refused pages by hand. So the file exists only where it was asked
for, and it says what it is.

## Cost

A caller of the library that reads `outputs` without reading `refused` now sees no file where it
used to see one. That is the purpose of the change. Every `RedactPlan` literal gains the field,
the owner's audit tests among them, where the field is the only change.
