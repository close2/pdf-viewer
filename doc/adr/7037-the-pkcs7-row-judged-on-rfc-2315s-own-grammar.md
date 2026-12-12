# 7037 — The PKCS #7 row is judged on RFC 2315's own grammar

Session 2854. Status: **accepted**, built in `crates/pdf-archive/src/table/interaction/pkcs7.rs` (`pkcs7_departure`),
read by `signature_object_conforms_to_pkcs7` in `crates/pdf-archive/src/table/interaction.rs`; the converter's answer
in `crates/pdf-archive-convert/src/decision/annotations_and_attachments.rs`. Context: ADR 5638 (the single-signer
row), ADR 6677; `doc/questions/Q2310` and `A2310`, which fetched the text. Clauses: ISO 19005-2 Annex B.1; RFC 2315
sections 3, 6.1, 6.4 to 6.7, 7 to 9.4 and 14. RFC 2315 is cited and paraphrased (`doc/third-party-data.md`).

## The question

Annex B.1 asks that the signature value be a PKCS #7 object conforming to RFC 2315. The row stayed `Unchecked`
because the tree held only RFC 5652's object, which `pdf_signature::cms` reads, and judging by it would be deciding
that the two are one. A2310 fetched RFC 2315, so the comparison can be argued and the older object judged.

## The comparison, member by member

| member | RFC 2315 | RFC 5652, as `pdf_signature::cms` names it | judged here |
|---|---|---|---|
| `SignedData.version` | 1 (section 9.1; note 2 lets a processor accept 1.4's 0) | 1, 3, 4 or 5 | anything but 1; a 0 is reported with note 2 said |
| `digestAlgorithms` | a `SET OF` algorithm identifiers | the same | the shape |
| content signed | `ContentInfo`: the type's own value under `[0] EXPLICIT` (section 7); `Data` an `OCTET STRING` (section 8), the other five `SEQUENCE`s (sections 9 to 13) | `EncapsulatedContentInfo`, whose `eContent` is always an `OCTET STRING` | `data` not an `OCTET STRING`, a section 14 type not a `SEQUENCE`; a type RFC 2315 does not define is not judged |
| `certificates [0]` | an X.509 `Certificate` or an `extendedCertificate [0]` (section 6.5) | adds `v1AttrCert [1]`, `v2AttrCert [2]`, `other [3]` | the three additions |
| `crls [1]` | `CertificateRevocationList`s (section 6.1) | adds `other [1]` revocation information | the addition |
| `SignerInfo.version` | 1 (section 9.2) | 1 or 3 | anything but 1 |
| signer's identifier | `issuerAndSerialNumber` (sections 9.2, 6.7) | adds `subjectKeyIdentifier [0]` | the addition |
| signing algorithm | `digestEncryptionAlgorithm`: a `DigestInfo` encrypted with the signer's private key by an algorithm with encryption and decryption operations (sections 6.4, 9.4) | `signatureAlgorithm`, any scheme | RSASSA-PSS, DSA, ECDSA and EdDSA reported; PKCS #1 v1.5 RSA passes (section 9.4's note 1); an unrecognised identifier is not judged |
| signed attributes | required when the content is not `data`; then holding content-type, equal to the content's type, and message-digest (section 9.2) | the same | presence, the type's value, the digest's shape |
| an `Attribute` | a type and one or more values (section 3) | the same | an empty value set |
| member order and count | sections 7, 9.1 and 9.2's sequences | the same | anything else in a position, or after the last member |

The reader is the module's own, positional, over `pdf_signature::der`: `cms` reads by shape so that a verifier
tolerates what it can, and a conformance judgement needs the opposite. What it does not judge, each for its reason:
DER and the count of signers (the single-signer row's sentence), the message digest's value and the `DigestInfo`
an RSA signature decrypts to (the bytes and the key, `pdf_signature::verdict`'s), a content type RFC 2315 leaves
undefined. The PKCS #9 identifiers of the two required attributes come from RFC 5652 section 11 through `cms`'s
constants, because PKCS #9 is not held.

## The signing-algorithm reading

Section 9.4 states a process — encrypt the encoding of a `DigestInfo` with the private key — and section 6.4 names
the algorithm one with encryption and decryption operations. PKCS #1 v1.5's signature is that process, and the
section's note 1 says so. An ECDSA, DSA or EdDSA signature encrypts nothing, and RSASSA-PSS encodes the digest as
something other than a `DigestInfo`. RFC 5652 renamed the member to admit them; Annex B.1 names the older object. So
an ECDSA-signed PDF/A-2 file is reported under this row. This is the reading most likely to surprise, and it is a
reading of a process clause rather than of a grammar: `doc/questions/Q2355` asks the owner whether it stands, and
withdrawing it is the one arm of `digest_encryption`.

## The decision

The row is `Implemented`. The converter answers it as the single-signer row: the signature value is removed behind
the `signature-assertion` loss, since re-encoding is re-signing.
