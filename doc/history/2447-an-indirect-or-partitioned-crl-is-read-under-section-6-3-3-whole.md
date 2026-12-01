# 2447 — An indirect or partitioned CRL is read under section 6.3.3 whole

Round 2447, in `pdf-viewer-lane4`, on main at `2fdaf7dcd`, read RFC 5280 section 6.3.3 whole but
for delta CRLs, where ADR 1067 had read it under the assumed distribution point alone and ADR
4199 had named only such points. ADR 4223.

- **`pdf-pki`** (`x509/locations.rs`): a `DistributionPoint` carries its `PointName` in every
  form, its `ReasonFlags` and its `cRLIssuer` `GeneralName`s; `issuing_distribution_point` reads
  section 5.2.5's extension (one `OnlyContains` kind at most), `general_names` section 5.3.3's
  `certificateIssuer`, refused past `MAX_LOCATIONS` rather than cut. Tests: three in
  `locations/tests.rs`.
- **`pdf-signature`'s `revocation`**: every point the certificate names, then the assumed one, is
  tried against every list — (b)(1) and (b)(2) against the list's scope, (d) and (l) as a per-reason
  coverage whose `Good` needs all eight reasons (`Undetermined::NotAllReasons` short of them), (f)
  through `Scope::crl_signers`, (j) by issuer and serial with `certificateIssuer` carried forward.
  `trust::Search::crl_signers` validates an indirect list's issuer to the target's anchor alone
  and takes it only with a `Good` status of its own (`Undetermined::CrlIssuerNotValidated`
  otherwise); the inner search asks no indirect issuers, one level deep. `Subject` gained `scope`.
- **`revocation::wanted`** names every point. Delta CRLs are untouched: (a)(2), (c), (h), (i) are
  conditioned on `use-deltas`, still false.
- Fixtures: `pdf-signature/tests/fixtures/scoped_revocation/` from `generate.py` (Python
  `cryptography`). Tests: five in `revocation/scoped_tests.rs`; each of attribution, coverage,
  the signer's validation, the point names, the user/CA confinement and the scope's name check
  was planted out and the tests failed. `a_non_critical_issuing_distribution_point_is_still_a_scope`
  now asserts an unreadable scope is `Unreadable(ScopeUnreadable)` rather than an unrecognised
  extension.

Ledger: §12.8.3.4.6 stays `implemented`; its note says section 6.3.3 whole, two tests added.

**Gates.** Over `-p pdf-pki -p pdf-signature`: fmt exit 0; clippy `-D warnings --all-targets` exit 0
after two lint fixes of this round's own code (`ReasonFlags::read`'s arithmetic; the scope's three
booleans became `OnlyContains`). The four worker binaries built, exit 0. Nextest `--lib --bins
--tests` under `xvfb-run -a` of those two and `pdf-archive`, `viewer-confined`, `viewer-host`,
`viewer-core`: exit 0, 2592 passed, nothing against `expected-failures-current.json` (empty).
Rustdoc of both crates exit 0. Fuzz `cargo check --bins` exit 101 on `fuzz_targets/revocation.rs`
(the new `entry_for` argument and `Subject::scope`), fixed — an indirect list's entry may be
another authority's, so "listed but not found" is asserted only of a list that is not indirect —
then exit 0. Conformance (after `git add -N`) exit 0, 488 passed. Launch (`tools/state.sh --round 2447 launch`,
counted) exit 0: 6 documents, 37 figures banded, 0 outside; nothing of this is on the launch path.
