# 6677 — Annex B.1's revocation information is the signed attribute, and not the `crls` member

Session 2809. Status: **accepted**, the owner's reading (`doc/questions/A2291`), carried out in
`crates/pdf-archive/src/table/interaction.rs` (`revocation_information_is_a_signed_attribute`'s comment) and
`crates/pdf-archive/src/coverage.rs` (Annex B.1's sentence map). Context: ADR 6438, which built the attribute row
and left the member unjudged; `doc/questions/Q2291`. Clauses: ISO 19005-2 Annex B.1; ISO 32000-1:2008, 12.8.3.3.1
and 12.8.3.3.2, which ISO 32000-2 §12.8.3.3.1 and §12.8.3.3.2 keep; RFC 2315 section 9.1; RFC 5652 section 5.1.

## The question

A CMS signature can hold revocation information in two places: inside a signer's attributes, as 12.8.3.3.2's
`adbe-revocationInfoArchival`, or in the signed-data object's own `crls` member (RFC 2315 section 9.1, RFC 5652
section 5.1), which sits outside every `SignerInfo` and so outside what the signature value covers. ISO 19005-2
Annex B.1 requires that the revocation information be a signed attribute of the signature. Q2291 asked whether
that sentence reaches a CRL held in the member, which the annex never names.

## What the texts say

ISO 19005 is cited and paraphrased here, never quoted (ADR 0187, `doc/third-party-data.md`), and so is ISO
32000-1:2008. Annex B.1 recommends, after ISO 32000-1:2008, 12.8.3.3.1, that timestamping and revocation
information be included; it requires that revocation information, and as much of the certificate chain as is
available, be captured and validated before the signature is completed; and it adds that the revocation
information shall be a signed attribute of the signature. Its NOTE 1 shows the annex making the base standard's
recommendations normative.

The base standard's clauses survive into ISO 32000-2 with the sentence the annex builds on unchanged in substance.
ISO 32000-2 §12.8.3.3.1 lists what the CMS object should contain:

> Revocation information as a signed attribute ( PDF 1.6 ): This attribute may include all the revocation
> information that is necessary to carry out revocation checks for the signer's certificate and its issuer
> certificates.

and §12.8.3.3.2 names that attribute:

> The adbe Revocation Information attribute object identifier is specified as follows using ASN.1 notation:

followed by `adbe-revocationInfoArchival OBJECT IDENTIFIER::= {adbe(1.2.840.113583) acrobat(1) security(1) 8}`.
Neither clause, nor the annex, names `SignedData.crls`.

## The decision

**The narrow reading.** Annex B.1's revocation sentence opens by pointing back to the information 12.8.3.3.1
recommends, and 12.8.3.3.1 recommends it *as a signed attribute*, the attribute 12.8.3.3.2 defines. The annex makes
that recommended form a requirement; the information it speaks of is the attribute's. A CRL or other revocation
choice held in the `crls` member is outside the sentence and is not a fault under it.

`signatures/revocation-information-is-a-signed-attribute` stays the one row for the sentence and judges what it
judged (ADR 6438): a signer that writes `adbe-revocationInfoArchival` among its unsigned attributes fails. The
`Unchecked` row `signatures/revocation-information-held-in-the-crls-member` is withdrawn, and the coverage map
carries the sentence by the attribute row alone. `pdf_signature::cms` does not record the member, and need not.

## What it costs

A signature whose only revocation information is an unsigned CRL in `crls` passes the annex, though that CRL
could have been added after signing — the case the capture-before-completion sentence is about. The owner accepted
that risk in choosing this reading over failing ordinary CMS tooling on a member the annex never names.

## Reopening

A corrigendum or erratum to ISO 19005-2 Annex B.1, or a later part's equivalent annex, that names the `crls` member
or states revocation information wherever the object carries it.
