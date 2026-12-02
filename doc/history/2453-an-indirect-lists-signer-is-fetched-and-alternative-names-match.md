# 2453 — An indirect list's signer is fetched, and alternative names match

Round 2453, in `pdf-viewer-lane3`, on main at `f0da1c71b`, took the four items round 2447 left
(ADR 4223): the revocation fuzz run, `issuerAltName`, an indirect list's signer, delta CRLs.

- **Fuzz** (`fuzz/fuzz_targets/revocation.rs`): `doc/verify.md`'s line (`-runs=1000000`) under `tools/bounded.sh --long`, seeded
  with the tree's 27 fixture CRLs and OCSP responses: 1 000 000 executions in 30 s, no crasher,
  coverage 681 to 1385 edges, corpus 27 to 799 entries. The target now also reads every
  input as a `caIssuers` answer, asserts an alternative name never loses an entry the
  distinguished name found, and that a named signer location is `http`/`https`.
- **Alternative names** (ADR 4248): `pdf_pki::x509::Extensions::issuer_alt_name`, read beside the
  chain (a critical one is still unrecognised); `revocation::Scope::issuer_alternative_names`; the
  assumed distribution point's `fullName` is the issuer's name and every `issuerAltName` name, and
  `CertificateList::entry_named` attributes an indirect list's entry by any of them
  (`entry_for` is it with none). Tests: two in `revocation/alternative_tests.rs` on new fixtures
  (`tests/fixtures/alternative_names/`, Python `cryptography`); both failed with each change
  planted out — the second read a revoked certificate as `Good`.
- **The signer fetched** (ADR 4247): `CertificateList::authority_info_access` (section 5.2.7);
  `wanted::crl_signers` names an untaken indirect list's `id-ad-caIssuers` in the new
  `Wanted::certificates` (also in `urls()` and `viewer-confined`'s answer);
  `wanted::published_certificates` and `cms::certificates_only` read a DER certificate or a
  certs-only message; `viewer-core` routes such a location as `RevocationKind::Certificates`, adds
  its certificates to the store's as candidates, and the DSS save writes them into `/Certs`.
  Tests: two in `alternative_tests.rs`, and `viewer-core/tests/fetched_crl_signer.rs` end to end
  (list, signer as certs-only, save, reopen) on `tests/fixtures/fetched_crl_signer/` — it failed
  with the candidate routing planted out.
- **Delta CRLs** (ADR 4249): not built. Section 6.3.1 (b) makes `use-deltas` an input, nothing read
  here sets it, and it is false; the ADR states the two answers that differ and the trigger.

Ledger: §12.8.3.4.6 stays `implemented`; its note names ADRs 4247 to 4249, three tests added.

**Gates.** Over `-p pdf-pki -p pdf-signature -p pdf-archive -p pdf-transform -p viewer-confined
-p viewer-host -p viewer-core`: fmt exit 0; the four worker binaries exit 0; clippy `-D warnings
--all-targets` exit 0 after three fixes of this round's own code; nextest `--lib --bins --tests`
under `xvfb-run -a` exit 0, 4198 passed, nothing against `expected-failures-current.json` (empty);
rustdoc of the four touched crates exit 0 after one private link fixed; fuzz `cargo check --bins`
exit 0; conformance (after `git add -N`) exit 0, 488 passed, once this record was finished;
launch (`tools/state.sh --round 2453 launch`, counted) exit 0: 6 documents, 37 figures banded,
0 outside. Nothing of this is on the launch path.
