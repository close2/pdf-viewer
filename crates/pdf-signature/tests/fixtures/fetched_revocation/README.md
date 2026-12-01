# Fetched revocation fixtures

Copies of five files `crates/viewer-core/tests/fixtures/fetched_revocation/generate.sh` wrote: a
test root (`root.der`), a signer it issued whose certificate names the distribution point
`http://crl.example.test/root.crl` and the OCSP responder `http://ocsp.example.test/responder`
(`leaf.der`), the root's current CRL (`crl.der`), OpenSSL's RFC 6960 request for the signer with a
SHA-1 `CertID` and no nonce (`ocsp-request.der`), and the fixed host instant the CRL is current at
(`host-time-unix.txt`). Every key was generated for the test and discarded; nothing names a real
server. `crate::revocation::wanted`'s tests read them.
