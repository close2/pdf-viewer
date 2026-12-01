# 2431 — Usage rights restated are said, and a listed signer's revocation is asked

Round 2431, in the worktree `pdf-viewer-lane3`, on main at `63804006d`. It took the two holes round
2405's record left. Each fix has a test seen to fail on main and pass with the fix. ADRs 4159 and
4160.

- **`/UR3` from the signed revision** (ADR 4159). Round 2406 (ADR 4063) had already read the rights
  from the signed revision and kept a dropped `/UR3`'s signature in the report; what was left was
  saying what the later revision did. `viewer_core::notes`' `Compared::of` keeps a
  `RightsRestated` (no longer named, rights restated, no UR transform, stated only later) and says
  it beside Table 258's ranking, as `restated_sentence` does for Table 257. Test:
  `notes.rs::what_a_later_revision_did_to_a_usage_rights_signature_is_said_beside_it` (red on main:
  no sentence), with a control.
- **An end-entity anchor's revocation** (ADR 4160). Under `EndEntityAnchors::Current` a current
  listed signer's status is asked through the first carried certificate that issued it (subject,
  signature under its key, version 3, `cA`, key usage, current), from the document's CRLs and OCSP
  responses; `Trust::Anchored`, `verdict::Anchored` and `Valid` carry `revocation_issuer`, and the
  listed sentence says which route answered. `Signature::trust_beside` offers the DSS `/Certs`
  (§12.8.4.2) after the signature's own. Tests: `revocation/tests.rs::an_end_entity_anchors_revocation_is_asked_through_the_issuer_the_document_carries`
  (red on main: `NotChecked`), `signature.rs::the_stores_certificates_are_candidates_beside_the_signatures_own`,
  `notes.rs::a_listed_signers_revocation_is_said_with_the_issuer_it_was_asked_through`.

Ledger: §12.8.2.3, §12.8.6, §12.8.4.3 and §12.8.3.4.5 were `implemented` and stay so.

Left: nothing is fetched (no route fetches a CRL or OCSP response); the anchor's issuer key is not
among TS 119 312 clause 9.5's assessed keys; `level::determine` does not take the store's
certificates.

**Gates.** Over `-p pdf-signature -p viewer-core -p viewer-host -p viewer-confined -p
pdf-transform -p pdf-archive -p viewer-ffi`: fmt exit 0; clippy `-D warnings --all-targets` exit 0;
`cargo build -p pdf-sandbox --bins` exit 0; nextest `--lib --bins --tests` under `xvfb-run -a`
exit 0, 4152 passed, 44 skipped, nothing against `expected-failures-current.json` (and 1407 passed
for the two touched crates after the last lint edit); rustdoc `-D warnings
--document-private-items` of `pdf-signature` and `viewer-core` exit 0; `cd fuzz && cargo check
--bins` exit 0; `cargo test -p conformance --no-fail-fast` exit 0 once this paragraph was written
(its only failure before was this record's own Gates paragraph).
