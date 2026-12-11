# 6438 — Revocation information is judged by the attribute ISO 32000-1 defines for it

Session 2779. Status: **accepted**. Context: ADR 1067, which reads the attribute's material in
`pdf-signature`; ADR 5638, the Annex B.1 row beside this one. Clauses: ISO 19005-2 Annex B.1;
ISO 32000-1:2008, 12.8.3.3.1 and 12.8.3.3.2; ISO 32000-2 §12.8.3.3.2; RFC 5652 sections 5.3 and 5.4.

## The reason that was stale

`signatures/revocation-information-is-a-signed-attribute` was unchecked because "the annex names no
identifier". The annex's sentence builds on the recommendation of ISO 32000-1:2008, 12.8.3.3.1, which
lists revocation information *as a signed attribute* among what a PKCS#7 signature value should
contain. The next subclause, 12.8.3.3.2, defines that attribute and prints its identifier, and
ISO 32000-2 keeps it word for word: "adbe-revocationInfoArchival OBJECT IDENTIFIER::=
{adbe(1.2.840.113583) acrobat(1) security(1) 8}". `pdf_signature::cms::ADBE_REVOCATION_INFO_ARCHIVAL`
already holds it. The identifier is the base standard's, not a convention.

## The condition

A signature field's value whose signed-data object has that attribute among its signer's unsigned
attributes fails the row. The annex makes the base standard's *as a signed attribute* a requirement,
and RFC 5652 section 5.3 sets the two sets apart.

## Not judged, each for its own reason

- **Presence.** The annex keeps the base standard's recommendation as a recommendation.
- **Capture before signing.** Process; a signed attribute is under the signature value (RFC 5652
  section 5.4), which is the one trace the process leaves, and that trace is this check.
- **Revocation information held elsewhere**: the signed-data object's own `crls` member, or another
  standard's attribute. The annex's revocation information is the information 12.8.3.3.1
  recommends. Whether the sentence also reaches a CRL in a member no attribute names is not settled
  by the text, and `pdf_signature::cms` does not record that member. A round that settles the
  reading first adds the member to that reader.
- **An attribute past the reader's sixty-four.** `SignedData::attributes` stops there.

No veraPDF or Isartor file exercises the sentence. The veraPDF corpus has no Annex B folder, and
Isartor is part 1. The unit test builds the attribute into the tree's one CMS fixture in both sets,
and checks that the reader sees each placement before it judges. The converter's answer is the other
B.1 rows' answer: the value is removed, and the signature's assertion is the loss.
