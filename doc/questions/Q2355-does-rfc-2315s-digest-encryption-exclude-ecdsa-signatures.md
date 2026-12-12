# Q2355 — Does RFC 2315's digest-encryption exclude ECDSA, DSA, EdDSA and RSASSA-PSS signatures from PDF/A-2?

Source: round 2854; ADR 7037. Status: **open** — answered when `A2355-does-rfc-2315s-digest-encryption-exclude-ecdsa-signatures.md`
exists beside this file. Nothing waits on it: the row is built with the suggested answer.

## What was found

ISO 19005-2 Annex B.1 asks that a signature value be a PKCS #7 object conforming to RFC 2315. RFC 2315 section 9.4
makes the signer's `encryptedDigest` the encoding of a `DigestInfo` encrypted with the signer's private key, and
section 6.4 names the algorithm one with encryption and decryption operations (both paraphrased). PKCS #1 v1.5 RSA is
that process (section 9.4's note 1). ECDSA, DSA and EdDSA encrypt nothing, and RSASSA-PSS does not encode a
`DigestInfo`; RFC 5652 renamed the member `signatureAlgorithm` to admit them.

The row `signatures/signature-object-conforms-to-pkcs7` now reports a PDF/A-2 signature made with any of the four.
That is a reading of a process clause rather than of RFC 2315's grammar, and it will name real files that the
other validators pass; veraPDF does not check the annex's PKCS #7 sentence.

## The question

1. **Does section 9.4 bind the algorithm?** Suggested: yes, as built — the annex names the older object, and the
   older object's signature is an encryption of a `DigestInfo`.
2. If no: the row keeps its grammar checks (versions, the signer's identifier, the certificate and CRL choices, the
   encapsulated content, the attributes) and the algorithm arm of `digest_encryption` is withdrawn.
