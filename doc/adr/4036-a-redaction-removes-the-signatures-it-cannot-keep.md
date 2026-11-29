# 4036 — A redaction removes the signatures it cannot keep, and keeps its permanent identifier

Session 2399. Status: **accepted**. Context: review 2387 findings Y19 and Y20; ADR 3969;
ADR 3971; ISO 32000-2 §12.8.1, §12.8.2.2, Table 225, §14.4.

## The decision

`redact` writes a whole file through the serializer, so its output is never the byte sequence a
signature's `/ByteRange` was computed over. It now takes the rule every other whole-file verb
takes (`signatures.rs`, ADR 3969), through the same code: `optimize::unsigned_objects` gives the
edits, each signed field and an indirect interactive form dictionary whose `/SigFlags` changes
take a reserved slot filled with the edit, and the catalog — written without `/Perms`, its
direct `/AcroForm` with Table 225's bit 2 cleared where no signature is left — is replaced
rather than copied, so `/Perms` is never walked. `optimize::report_unsigning` names each field
and the certification.

The redacted file is the same document with content removed, so under ADR 3971's classification
it keeps the source's `/ID[0]` and states a new `/ID[1]`.

## Cost

An object another removal already restated (a field whose value the region took, ADR 3947, or an
interactive form dictionary written without XFA) keeps that restatement and is not edited again.
For an interactive form dictionary that means Table 225's bit 2 may stay set where every signature
went — a claim an interactive processor answers by asking before a full save, nothing worse. For a
signed field it means the `/V` crosses as that restatement states it, while the warning still
names the field as removed; the shape needs a signature widget under the region, and making the
restatement drop `/V` too is the follow-up if a test shows it.
