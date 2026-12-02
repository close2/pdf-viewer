# 4236 — A fresh copy states no signature that no longer covers it

Session 2450. Status: **implemented**. Amends ADR 4219's consequences and ADR 4220's report.
Context: ADRs 3969 and 4036 (the whole-file verbs' unsigning); ISO 32000-2 §12.8.1, §12.8.2.2,
§12.8.2.3, Table 225.

## Context

`pdf_syntax::write::fresh_copy` writes a document whole. A signature's `/ByteRange` covers bytes
of the file it was signed in, and in the copy those bytes are not where it says. §12.8.1:
"Differences between the two indicates that modifications have been made since the document was
signed and thus the signature shall be considered invalid." The copy carried every signature,
`FreshCopy::signed` said so, and the core reported that each would read as altered.

## What the standard decides, and what it leaves

It decides that every such signature is invalid in the copy. It does not decide what a full save
does with them. Table 225's `AppendOnly` foresees that a full save invalidates them: "Interactive
PDF processors may use this flag to inform a user requesting a full save that signatures will be
invalidated and require explicit confirmation before continuing with the operation." The
confirmation is already asked for: a window never writes the copy unasked (ADR 4220). Keeping the
broken signatures and removing them both conform. **So this is a choice.**

## Decision

- **The copy states no signature.** Each signed field crosses without its `/V`. The catalog
  crosses without `/Perms`, whose `/DocMDP` and `/UR3` are signatures too. Table 225's bit 2 is
  cleared where no signature is left. This is the answer every whole-file verb in `pdf-transform`
  already gives (ADRs 3969 and 4036). A signature that verifies false tells a reader of the copy
  that somebody tampered with it, which is untrue. The signed original still holds every
  signature, unchanged.
- **One implementation.** `Unsigning`, the field-hierarchy walk (`form_fields`) and the edits
  (`Unsigning::unsigned_objects`) moved from `pdf-transform`'s `signatures`, `merge` and `optimize`
  down into `pdf_syntax::serialize::unsigning`, beside the closure walk ADR 4219 moved. `merge`,
  `split`, `optimize`, `redact` and `fresh_copy` all call it. The warnings stay in `pdf-transform`.
- **Read through the edit log.** `fresh_copy` reads the walk and the edits with the reader's
  edits standing in, so an edit to the catalog or a field survives the removal.
- **Said out loud.** `FreshCopy::unsigning` and `Written::unsigned_copy` name every field that
  was unsigned, whether `/Perms` went, and whether a signature could not be removed (a direct
  field, or one deeper than the walk goes). The core reports one sentence for each.

## Consequences

Tests: `pdf-syntax/tests/fresh_copy.rs` and viewer-core's `editing::tests`. The rule for printing
a field name in the core's note is `text_string` over the fully qualified name. That reads a
UTF-16 partial name joined to another as one string, so the note may show it imperfectly.
