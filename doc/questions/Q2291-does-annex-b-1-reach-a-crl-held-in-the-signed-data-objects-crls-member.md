# Q2291 — Does ISO 19005-2 Annex B.1 reach a CRL held in the signed-data object's `crls` member?

Source: round 2790; ADR 6438, which left the member unjudged; ADR 5638, the Annex B.1 row beside it.
Status: **open** — answered when `A2291-does-annex-b-1-reach-a-crl-held-in-the-signed-data-objects-crls-member.md` exists beside this file.

## What was found

Annex B.1 of ISO 19005-2 (cited, not quoted, as `doc/third-party-data.md` requires) recommends, after
ISO 32000-1:2008, 12.8.3.3.1, that timestamping and revocation information be included; requires that
revocation information, and as much of the certificate chain as is available, be captured and validated
before the signature is completed; and adds that the revocation information shall be a signed attribute
of the signature. `signatures/revocation-information-is-a-signed-attribute` judges that last clause
against the attribute 12.8.3.3.2 defines, `adbe-revocationInfoArchival`: a signer that writes it among
its unsigned attributes fails (ADR 6438).

A signature can hold revocation information in a second place. The annex requires the object to conform
to RFC 2315, and RFC 2315 section 9.1 gives `SignedData` a member `crls [1] IMPLICIT
CertificateRevocationLists OPTIONAL`, described as a set of certificate-revocation lists meant to be
enough to decide whether the certificates in the object have been revoked. RFC 5652 section 5.1 keeps it
as `crls [1] IMPLICIT RevocationInfoChoices OPTIONAL`, "a collection of revocation status information",
and section 10.2.1 widens it to other formats, OCSP responses among them. The member sits outside every
`SignerInfo`, so RFC 5652 section 5.4's digest does not cover it.

The text does not decide between two readings. The annex's revocation sentence opens by pointing back
to the information 12.8.3.3.1 recommends, and 12.8.3.3.1 recommends it *as a signed attribute*. On that
reading, the annex makes the base standard's recommended form a requirement, as its NOTE 1 says the
first sentence of the annex does for 12.8.1, and a CRL in `crls` is not what it speaks of. But the
revocation information its last clause names can also be read as any the signature carries. On that
reading, a CRL in `crls` is revocation information that is not a signed attribute, and it fails. Neither
the annex nor 12.8.3.3.1 names the member. 12.8.3.3.2 says only that CRLs, being large, should not be
embedded in the PKCS#7 object.

Meanwhile the tree carries `signatures/revocation-information-held-in-the-crls-member` as `Unchecked`,
with its reason naming this file. `pdf_signature::cms` does not record the member, so nothing judges it.

## Why it needs the owner

Either reading is a decision about what PDF/A-2 forbids, and each misreads one class of file. The first
reading misses a signature whose only revocation information is unsigned. That information could have
been added after signing, which is what the annex's capture-before-completion sentence is about. The
second reading fails signatures that ordinary CMS tooling writes, on a member the annex never names.

## The question

1. **The narrow reading.** Annex B.1's revocation information is the information 12.8.3.3.1
   recommends, carried in 12.8.3.3.2's attribute. A CRL in `crls` is outside the sentence. Cost: no
   code. The `Unchecked` row is withdrawn, and an ADR records the reading in its place. Risk: an
   unsigned CRL passes the annex.
2. **The broad reading.** Any revocation information the signature value carries outside a signed
   attribute fails: a CRL, or any other `RevocationInfoChoice`, in `crls`. Cost: `pdf_signature::cms`
   records the member, a public type change that owes the fuzz check. The row gets a predicate and
   fixtures: a value signed with `openssl cms -sign -crlfile`, in the way the tree's other CMS
   fixtures were made. A census of the signed files in the corpora counts which verdicts move. The
   converter's answer is the one the other Annex B.1 rows have: the value is removed behind
   `signature-assertion`. Risk: files signed by tools that put CRLs in `crls` are reported, on a
   strictness the annex may not intend.
3. **A reading between them.** `crls` fails only where the signer carries no signed
   `adbe-revocationInfoArchival` attribute, so a signature with none of its revocation information
   signed. Same cost as 2. No sentence of the annex states this condition. It is listed so that the
   choice is between all three.

Suggested answer: 1. It is the reading the annex's own words point at: its revocation sentence
refers back to 12.8.3.3.1's recommendation, and NOTE 1 shows the annex making the base standard's
recommendations normative. A failure condition should come from a sentence that states it,
and no sentence names the `crls` member that RFC 2315, which the annex requires, provides.
