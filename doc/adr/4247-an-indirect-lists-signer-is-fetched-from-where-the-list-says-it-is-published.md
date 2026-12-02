# 4247 — An indirect list's signer is fetched from where the list says it is published

Session 2453. Status: **accepted**. Amends ADR 4199's decisions (what is named), ADR 4201 (what a
fetched location is read as) and ADR 4215 (what the save writes). Context: ADR 4223 (step (f) for an
indirect list), ADR 4216 (Shift+R), RFC 5280 sections 4.2.2.1, 5.2.7 and 6.3.3 (f).

## Context

ADR 4223 verifies an indirect CRL only under a certificate of its issuer that validates to the
target's own anchor with a `Good` status of its own, and otherwise answers
`Undetermined::CrlIssuerNotValidated`. Where the document carried no such certificate the reader
could do nothing about it: Shift+R fetched the list, and nothing named where its signer is.

## Decision

- **The list names it.** Section 5.2.7 lets a CRL carry `authorityInfoAccess`, whose
  `id-ad-caIssuers` locates "certificates for the CRL issuer". `CertificateList` carries the
  extension undecoded; `revocation::wanted::crl_signers` names its `http`/`https` locations for each
  indirect list in the material that step (b)(1) would take for one of the certificate's points
  (its `cRLIssuer` names the list's issuer) and whose issuer is none of `Scope::crl_signers`.
  `Wanted::certificates` carries them, after the CRLs and the OCSP GETs in `Wanted::urls`, and
  `viewer-confined`'s answer carries the third list.
- **What comes back is read in either of section 4.2.2.1's forms** — "a single DER encoded
  certificate ... or a collection of certificates in a BER or DER encoded "certs-only" CMS
  message" — by `wanted::published_certificates` (a certs-only message signs nothing, so
  `cms::certificates_only` reads its `certificates` without asking for a signer).
- **It is a candidate, never an answer**: `viewer-core` adds each such certificate to the ones the
  document's store holds, and ADR 4223's rule takes it — validated to the target's anchor, its own
  status `Good`, `cRLSign` where it states a key usage. A certificate that validates under no
  anchor of the reader's changes nothing.
- **The save writes it into `/Certs`** (Table 261: "each containing one DER-encoded X.509
  certificate"), a certs-only message as its certificates, beside the lists, by ADR 4215's update.

## Consequences

Indirect lists take two fetches: the list first, which names its signer, then the signer. The
locations a document's own certificates name are no longer the only ones a host may be handed
material for: a list the host already fetched can now name one more, still bounded by the
material's lists and by one answer per location.
