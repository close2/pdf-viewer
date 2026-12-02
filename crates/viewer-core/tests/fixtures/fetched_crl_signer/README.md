# Fetched CRL signer fixtures

Offline test inputs for fetching an indirect CRL's signer (ADR 4247). `signed.pdf` carries a real
detached CAdES signature and **no DSS** (`../fetched_revocation/make_pades.py`). Its signer was issued
by a CA the root (`root.der`) issued; the signer's one distribution point is
`http://crl.example.test/indirect.crl` with `cRLIssuer` the list signer (RFC 5280 section 4.2.1.13),
and the CA's is `http://crl.example.test/root.crl`. `indirect.crl` is the list signer's indirect list
(section 5.2.5), naming nothing revoked, whose `authorityInfoAccess` (section 5.2.7) names
`http://ca.example.test/signer.p7c`; `signer.p7c` is the list signer's certificate (`signer.der`,
issued by the root) as a "certs-only" CMS message; `root.crl` is the root's list, naming nothing.
Every list is current at 2026-10-01T00:00:00Z. No server is named that exists (`.test`, RFC 2606).

`generate.sh NEW_OUTPUT_DIRECTORY` regenerates equivalent inputs with ephemeral keys, which it
deletes (`hierarchy.py`, Python's `cryptography`; OpenSSL signs); it checks the CMS signature and
the PDF's syntax (qpdf, a syntax check only) before publishing.
