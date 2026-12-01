# 2441 — Revocation is fetched through the host's port when the reader allows it

Round 2441, in `pdf-viewer-lane4`, on main at `155e4ff73`, built ADR 4197's steps 1 to 4; each
step's test was seen to fail with the step planted out. ADRs 4199 to 4202.

- **`pdf-pki` reads RFC 5280's two location extensions** (ADR 4199). `Extensions` carries
  `crl_distribution_points` and `authority_info_access` undecoded; `x509::distribution_points` and
  `x509::access_descriptions` decode them on asking. Test:
  `x509/locations/tests.rs::a_certificate_names_its_distribution_points_and_its_access_locations`.
- **`pdf-signature` names where a status that is not good can be had** (ADRs 4199, 4200).
  `trust`'s walk fills `Validation::wanted` for each certificate whose (a)(3) answer is not
  `Good`; `revocation::wanted` keeps all-reasons, own-issuer, `http`/`https` points and composes
  RFC 6960 section 4.1.1's request (SHA-1 `CertID`, RFC 5019) as Appendix A.1's GET.
  `Signature::revocation_wanted` is the path's answer. Test:
  `revocation/wanted/tests.rs::a_signer_nothing_answered_names_its_distribution_point_and_its_responder`,
  whose `CertID` matches OpenSSL's request for the same certificate.
- **`viewer-core`: `Query::RevocationLocations` and `Command::RevocationMaterial`** (ADR 4201). The
  material is kept beside the document (`Open::revocation_fetched`), read into every verdict's
  material, and said; a URL no certificate names is said and not read. Across `viewer-confined`'s
  protocol and the C ABI (`quorra_revocation_locations`, `_location`, `_material`, and the C#
  declarations). Test: `tests/fetched_revocation.rs`, CRL and OCSP routes, over a fixture its
  `fixtures/fetched_revocation/generate.sh` makes with keys it discards.
- **`viewer-host::revocation_fetch`** (ADR 4202): `may_fetch_revocation` at the `Submissions` level
  (`ask` by default, every URL named), `Submitter::fetch_revocation` through `submit::fetch`, and
  `Returned::follow_up` handing a 2xx on. Test: `tests/fetch_revocation.rs`, a loopback server.

Ledger: §12.8.3.4.7, §12.8.4.2 and §12.8.4.3 were `implemented` and stay so.

Left: ADR 4197's step 5 (the GTK, Qt and Windows window act); a DSS save of fetched material.

**Gates.** Over `-p pdf-pki -p pdf-signature -p viewer-core -p viewer-confined -p viewer-host -p
viewer-ffi -p viewer-ui -p pdf-transform -p pdf-archive`: fmt and clippy `-D warnings --all-targets`
exit 0; the three worker binaries built, exit 0; nextest `--lib --bins --tests` (and `-p
pdf-syntax`) under `xvfb-run -a` exit 100, 4920 of 4925 — four this round's own counts (the query
list, the ABI's entry points, the C# layer), fixed, and one headless window with no X display; all
five passed re-run, so nothing against `expected-failures-current.json`; rustdoc of the six library
crates exit 0; fuzz `cargo check --bins` exit 0; conformance exit 101 on this record's unwritten
gates alone, `--test records` exit 0 after. The counted launch (`tools/state.sh --round 2441
launch`) was stopped unrun after 1 844 s queued behind round 2439's clock hold: it is owed; `pdf-pki`
adds two identifier comparisons per extension of a certificate read, none where none is read.
