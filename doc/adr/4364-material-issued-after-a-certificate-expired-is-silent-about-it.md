# 4364 — Material issued after a certificate expired is silent about it

Session 2510. Status: **accepted**. Context: review 2468 finding S01; ADR 1067 section 2 (no
evidence is Unknown, never Good); RFC 5280 sections 3.3 and 5.1.2.6; RFC 6960 section 4.4.4;
ETSI EN 319 102-1 V1.4.1 clause 5.6.2.2.4 NOTE 3.

RFC 5280 section 3.3 lets an issuer remove a revoked certificate's entry once one regularly
scheduled CRL issued past the certificate's validity has carried it. So a list issued after a
certificate expired may be silent about its revocation, and its silence is no evidence that the
certificate was not revoked. EN 319 102-1's NOTE 3 states the same scope: "this includes the fact
the certificate is not expired at the issuance date of the revocation data, unless the issuing CA
states that it provides revocation status information for expired certificates (for instance,
using the CRL extension expiredCertOnCRL)". On main such a list, and an OCSP "good" produced after
the expiry, answered Good. Since ADR 4197 a list fetched today for a long-expired signer is the
usual case.

**Decision.** `Scope` carries the certificate's `notAfter` (`Scope::of` reads it). A CRL that does
not list the certificate and whose `thisUpdate` is after it is `Unknown(IssuedAfterExpiry)`. The
exception is a list that states X.509's `expiredCertsOnCRL` (2.5.29.60) at or before that instant,
now read into `CertificateList::expired_certs_on_crl`. An OCSP "good" whose `thisUpdate` is after
the expiry is the same unless its archive cutoff is at or before it. RFC 6960 section 4.4.4 makes
the archive cutoff the responder's statement of how long it keeps a notice past expiry. A
revocation an entry states is still a revocation. A certificate whose validity was not given
(`not_after: None`) is not judged by this rule.

**Evidence.** `revocation/silence_tests.rs`, on fixtures `tests/fixtures/silence_in_scope/generate.py`
issued. With the check disabled the list and the OCSP response issued after the expiry answered
Good. Now they answer Unknown. The list from before the expiry and the one keeping expired entries
from before it still answer Good.

**Cost.** One comparison per list or response asked. A signer whose CA publishes no
`expiredCertsOnCRL` and no archive cutoff, asked about after its certificate expired, now reads
Unknown unless the document's own store kept material issued in time. That is §12.8.4.3's DSS's
purpose.
