# Fetched revocation fixtures

Offline test inputs for a revocation fetch (ADRs 4197, 4199 to 4202). `signed.pdf` carries a real
detached CAdES signature, an exact cross-reference table and **no DSS**; its signer's certificate
(`leaf.der`, issued by `root.der`) names RFC 5280 section 4.2.1.13's distribution point
`http://crl.example.test/root.crl` and section 4.2.2.1's OCSP responder
`http://ocsp.example.test/responder`. `crl.der` is the root's CRL and `ocsp-response.der` the
root's answer to `ocsp-request.der` (OpenSSL's request, SHA-1 `CertID`, no nonce), both current at
the fixed host instant **1796132352** (`host-time-unix.txt`). No server is named that exists
(`.test`, RFC 2606).

`generate.sh NEW_OUTPUT_DIRECTORY` (with `CRL_URL` and `OCSP_URL` to name other locations, as
`../fetched_revocation_loopback/` does) regenerates equivalent inputs with ephemeral keys, which it
deletes; it checks the CMS signature, the signer's path, the CRL's signature, the OCSP response and
the PDF's syntax (qpdf, a syntax check only) before publishing. Regeneration changes every key,
signature, hash and the instant. `crates/pdf-signature/tests/fixtures/fetched_revocation/` holds
copies of five of these files.
