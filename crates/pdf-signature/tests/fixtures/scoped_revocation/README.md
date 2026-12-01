# Scoped revocation fixtures

What `generate.py` wrote (`python3 -I generate.py`, Python's `cryptography`), for RFC 5280 section
6.3.3 over distribution points that name another CRL issuer or a subset of the reasons. Every key was
generated for the test and discarded; nothing names a real server.

- `root.der` the anchor; `ca.der` an authority it issued; `signer.der` a list signer it issued
  (`cRLSign`); `root.crl` the root's list, naming nothing.
- `leaf-kept.der`, `leaf-named.der`, `leaf-carried.der` (serials 1001 to 1003, issued by the CA)
  name one point whose `cRLIssuer` is the signer; `indirect.crl` is the signer's indirect list,
  whose first entry is the root's 1001, second the CA's 1002, and third states no issuer and is the
  CA's 1003 by section 5.3.3's carrying forward.
- `stranger.der` another anchor, `stray-signer.der` a certificate it issued under the signer's
  name, and `stray-indirect.crl` the same list signed by that key.
- `leaf-partitioned.der`, `leaf-compromised.der` (serials 2001, 2002) name two points, the
  compromise reasons and the rest; `compromise.crl` (naming 2002) and `routine.crl` are the CA's
  two partitions.
- `authorities-only.crl` is the CA's list of CA certificates alone, `users-only.crl` the root's of
  end-entity certificates alone.

The tests ask at 2026-10-01T00:00:00Z, inside every window.
