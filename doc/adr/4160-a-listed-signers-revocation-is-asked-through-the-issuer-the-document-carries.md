# 4160 — A listed signer's revocation is asked through the issuer the document carries

Session 2431, a fix round. Status: **implemented**. Context: ADR 4059 (`EndEntityAnchors::Current`,
whose Consequences name this as not built); ADR 4005; ISO 32000-2 §12.8.3.4.5 (b), §12.8.4.2,
§12.8.4.3; RFC 5280 sections 6.1.3 (a)(2) and (a)(3), 6.1.4 (k) and (n), 6.3.3; ETSI EN 319 102-1
V1.4.1 clause 5.2.6.4; ETSI TS 119 172-4 V1.2.1 REQ-4.2-03 d).

## Context

A trusted list that publishes the signer's own end-entity certificate as a service identity makes
the reader's listed run a path of no certificates (ADR 4059). Nothing issued that target *on* the
path, so its revocation was always `NotChecked`, and under the default `RevocationMustBeGood` the
signer was never called valid — even where the document carries the issuing authority's
certificate and a CRL or OCSP response that authority signed about the signer.

## Decision

- **Asked through the issuer.** `trust::validate_constrained`, under `EndEntityAnchors::Current`
  and for a current anchor, looks among the candidate certificates for the first whose subject is
  the target's issuer name, whose key the target's own signature verifies under, and which RFC
  5280 would admit as an issuer at the instant asked about: version 3, `cA` true, key usage not
  forbidding certificate signing, current. That key is the one that issued the anchor and no other,
  so section 6.3.3 is run with it exactly as one step up a path would be, over the same material;
  delegated responders are named as on a path.
- **Said.** `Trust::Anchored` gains `revocation_issuer`, carried into `verdict::Anchored` and
  `Valid`; `notes`' listed sentence says whether the status was asked, through the issuer the
  document carries, by a CRL or an OCSP response the document holds — or why it was not: no issuer
  carried, or no material.
- **The store's certificates are candidates.** §12.8.4.2 puts certificates "when not already
  present in the signature" in the DSS, so `Signature::trust_beside` offers its `/Certs` after the
  signature's own, each once; `notes` passes them for both the listed and the local run.

RFC 5280 section 6.3.3 (f) asks that a CRL issuer's own path end at the anchor the certificate's
path ends at, which an end-entity anchor cannot issue; this is therefore a construction, argued by
the signature binding the issuer's key to the anchor, and written down as one.

## Consequences

Nothing is fetched: this program has no route that fetches a CRL or an OCSP response, and none is
added; the status is asked of what the document holds, and the sentence says so. The issuer's key
is not yet among the keys ETSI TS 119 312 clause 9.5 is asked about (`applicability::Asked::path`
holds the path's, and a path of none holds none). `level::determine` keeps
`Unconstrained` and does not take the store's certificates. Tests: `revocation/tests.rs`'s
`an_end_entity_anchors_revocation_is_asked_through_the_issuer_the_document_carries` (failed on
main: `NotChecked`), `signature.rs`'s
`the_stores_certificates_are_candidates_beside_the_signatures_own`, and `notes.rs`'s
`a_listed_signers_revocation_is_said_with_the_issuer_it_was_asked_through`.
