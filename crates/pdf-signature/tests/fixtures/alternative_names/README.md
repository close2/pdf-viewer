# Alternative-name fixtures

What `generate.py` wrote (`python3 -I generate.py`, Python's `cryptography`), for RFC 5280 section
6.3.3's two name comparisons that section 4.2.1.7's `issuerAltName` reaches. Every key was generated
for the test and discarded; nothing names a real server.

- `root.der` the anchor; `ca.der` an authority it issued; `signer.der` a list signer it issued
  (`cRLSign`), and `signer.p7c` the same certificate as a "certs-only" CMS message (section
  4.2.2.1's other form); `root.crl` the root's list, naming nothing.
- `leaf-alias-listed.der`, `leaf-alias-kept.der` (serials 3001, 3002, issued by the CA) state the
  CA's alternative name `http://ca.example.test/` in `issuerAltName` and name no distribution
  point; `leaf-plain.der` (3003) states none. `alias.crl` is the CA's list whose issuing
  distribution point is named by that alternative name alone, listing 3001 and 3003.
- `leaf-indirect.der` (3004, with the alias) and `leaf-indirect-plain.der` (3005, without) name one
  point whose `cRLIssuer` is the signer; `indirect.crl` is the signer's indirect list, whose two
  entries each name their certificate issuer by the alias alone (section 5.3.3's
  `certificateIssuer`), and whose `authorityInfoAccess` (section 5.2.7) names
  `http://ca.example.test/signer.der` as where the signer's certificate is published.

The tests ask at 2026-10-01T00:00:00Z, inside every window.
