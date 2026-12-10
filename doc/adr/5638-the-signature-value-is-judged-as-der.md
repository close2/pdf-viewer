# 5638 — The signature value is judged as DER, with one signer and its certificate

Session 2679. Status: **accepted**.
Context: ISO 19005-2 Annex B.1; ADR 0215 (the tolerant reader); round 2672's record, which named
this row as waiting on strict DER in another crate.

## Context

`signatures/signature-is-a-single-signer-cms-object` was unchecked because the reader the CMS parse
uses accepts X.690's indefinite lengths on purpose (RFC 5652 section 2 allows them in a CMS object),
so a predicate on the parse could say *parses as CMS* and not *is DER*. The row's reason said the
fix was a change to that reader. It was not needed: `pdf_pki::der::is_canonical` (re-exported as
`pdf_signature::der`) already walks every value at every depth and names the first departure from
clause 10.1's length rules, clause 10.2's strings, clauses 11.1, 11.2.1, 11.6, 11.7 and 11.8, and
clauses 8.3.2 and 8.19.2's minimal integers and identifiers, each tested against its clause. The
row's reason had not been read against the reader since that function was written.

## Decision

The row is implemented over three existing readers: `is_canonical` for *DER*, `cms::signed_data`
for *PKCS#7 object*, and the parse's signer count with `signature::signer_certificate` (now public)
for *exactly one signer* and *the signer's certificate*. The object judged is the first ASN.1 value
of `/Contents`: zero bytes after it are the room a producer reserved before the value existed, and
any other byte after it is a finding.

Left unchecked beside it, each for its own reason: `signature-object-conforms-to-pkcs7` (the annex
names RFC 2315, which is not held), `revocation-information-is-a-signed-attribute` (the annex names
no identifier), `pades-profile` (ISO 14533-3 is not held).

## Consequences

- An Adobe-style `30 80` signature fails the row where it passed before. The tolerance stays in the
  reader, where RFC 5652 asks for it; the row judges what Annex B.1 asks for.
- The converter answers the row as it answers the digest row: the signature value is removed and
  the signature's assertion is the loss (`decision/annotations_and_attachments.rs`). Re-encoding
  the value would change the octets the signer signed, which is the signer's act and not this verb's.
- `is_canonical` reads the low-tag-number form only, as the whole reader does; no structure RFC 5652
  or RFC 5280 defines uses another, and a value that did would be misread. That limit is the
  reader's, recorded here rather than closed.
