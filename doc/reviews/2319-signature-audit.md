# 2319 — Signature validation audited against §12.8 and the held ETSI texts

Round 2319, read-only, on main at `e775f4b21`. It asks what binds to what in `pdf-signature` and
`pdf-pki`, read against ISO 32000-2 §12.8.1 to §12.8.6 (Tables 255 to 262) and the texts the tree
holds: ETSI EN 319 102-1 V1.4.1, TS 119 172-4 V1.1.1 and V1.2.1, EN 319 122-1, TS 119 312 and
RFC 5280. The findings, in 2038's schema with a severity, a failing test and a fix group, are in
[`2319-signature-audit/findings.json`](2319-signature-audit/findings.json): 13 findings, 4 high,
4 medium and 5 low. Nothing was fixed, and no `cargo` command ran.

## Method

- **Four censuses and one inventory went to Sonnet subagents.** The censuses covered `/ByteRange`
  and the MDP comparison, the CMS bindings, the path and revocation, and the verdicts and their
  wording, each with file:line and quoted code. The inventory listed the signature findings of
  reviews 2038, 2128, 2260, 2312 and 2313, so that none is filed again. Each flag that became a
  finding was re-read here against the code and the clause. Three flags were dropped: the ESS
  `issuerSerial`, the first `ESSCertID` only, and the PAdES attribute rules as reports. In each,
  the held texts let the tree do what it does (EN 319 102-1 clause 5.2.3 step 3 says "may", RFC
  5035 names the first identifier as the signer's, and TS 119 172-4 REQ-4.2-03 f)/g) says a format
  failure warns).
- **The texts were extracted and compared, not recalled.** `pdftotext` of both TS 119 172-4
  versions gave REQ-4.2-03 item by item. EN 319 102-1 and RFC 5280 were read in `doc/md/`.

## What holds

| question | verdict |
|---|---|
| `/ByteRange` arithmetic | Holds. The first offset must be 0, pairs must be ordered and must not overlap, sums saturate, and a range past the file is `Malformed`. The gap is decoded and compared with the parsed `/Contents` octets. A range ending short is `Unsigned { tail }` and is compared revision against revision. |
| digest and signed attributes | Hold for integrity. The ByteRange is hashed with the `SignerInfo`'s algorithm, and `message-digest` is compared. A missing `message-digest` is `NoDigestOfTheDocument` (2128-B01/B02 fixed). `signing-certificate(-v2)`'s hash is compared with the `sid`-selected certificate before the arithmetic, and §12.8.3.4.5 a)'s "considered invalid" holds. |
| path | RFC 5280 section 6.1 holds: chaining, signatures, `basicConstraints`, path length, `keyCertSign`, name constraints over five forms, the policy tree with mappings and inhibit, unknown critical extensions refused, and every certificate checked at one instant. Past validation at a proven instant is ETSI EN 319 102-1 clause 5.5.4's. |
| revocation | Absence is never good. A revocation after a proven best signature time does not reach the signature, and `invalidityDate` is preferred. OCSP's three CertID fields and its responder criteria are checked. CRL `thisUpdate`/`nextUpdate` freshness follows EN 319 102-1 clause 5.2.5. |
| timestamps | A signature timestamp's imprint is over the signature value. A document timestamp's is over the range. The time-stamping EKU is required. The chain is validated outermost-first, each token at the next one's instant. |
| EU levels | QES, QESeal, AdES/QC and AdES are named only for a listed path, by a re-run under REQ-4.2-03's revocation constraints. A locally valid path is named as locally valid and has no level. |

## Findings, in fix-group order

**F1 — the word binds what is signed** (G01, G02, G03, G05). The word *valid*, and the QES sentence
on a listed path, are reached from the digest and the key alone. Three things are found and
reported *beside* the word, and never stop it:

- **G01.** A `/DocMDP` change that Table 257 says "shall invalidate the signature" does not stop
  the word. The reader is told the signature is valid and, two sentences later, that the standard
  makes it invalid.
- **G03.** A `/ByteRange` that leaves out bytes other than its value, or that stops short of a
  revision, does not stop the word either.
- **G02.** §12.8.2.4's FieldMDP comparison is built and has no caller.
- **G05.** At `/P` 2 and 3, an unclassified change (a page's content replaced) is "unrankable",
  although the `Kind` comment and Table 257 both say no level permits it.

**F2 — revocation's answer** (G04, G07, G08).

- **G04.** The first OCSP response or CRL that answers wins, so a `good` response listed before a
  later revoking CRL makes a revoked signer valid. This breaks EN 319 102-1 clause 5.2.6.4's
  "shall use the latest issued instance". The teaching walk says the opposite of the code.
- **G07.** A `certificateHold` is said as "revoked", where the held texts call it indeterminate.
- **G08.** A non-critical IDP is ignored.

**F3 — TS 119 172-4 V1.2.1** (G06). The tree has held V1.2.1 since before the EU-level code was
written, and the code implements V1.1.1. V1.2.1 changes four things:

- REQ-4.2-03 h) requires a signed reference to the signing certificate.
- c) ii) now has two applicability rule sets.
- d) exempts end-entity anchors from constraints.
- REQ-4.4.2-03 is void.

So a signature with no `signing-certificate` attribute can be named QES today. Q1171 asks which
version governs.

**F4 — cryptographic constraints** (G09, G10).

- **G09.** MD5, SHA-1 and any RSA size reach the word *valid*. The TS 119 312 assessment that
  names them as legacy is shown only on a listed path (Q1172).
- **G10.** The signer certificate's `keyUsage` is never consulted.

**F5 — report wording** (G11, G12).

- **G11.** Two VRI sentences carry eighteen embedded spaces.
- **G12.** A VRI key is printed as a signature's identity and never computed.

**F6 — baseline levels** (G13). The reader is never told which baseline level the evidence
reaches. Nothing is mis-claimed. EN 319 142-1 is not held.

## Not read

- RFC 5652, RFC 3161, RFC 6960 and EN 319 142-1 are not held, so claims that need them were not
  filed. These are `SignedData.digestAlgorithms` not cross-checked, the hash in the signature
  algorithm OID not compared with the digest, OCSP `id-pkix-ocsp-nocheck` and the delegated
  responder's own status, and whether the TSA's EKU is critical. The censuses record each one.
- TS 119 612 is not held as a text (doc/todo/77 fetches it to scratch). The trusted-list reader,
  clauses 4.3 to 4.7 of TS 119 615, and the XML signature were taken as built and not re-audited.
  2313-S04 covers the XML signature's bounds.
- The 2313 findings (S03, S04, S05, S09) and 2312-A07 (the teaching walk's stage 1) stand and are
  not repeated here.
- The policy enforcement (`policy_rules`, TS 119 172-2 and -3) and the attribute-certificate
  reader were not read.
