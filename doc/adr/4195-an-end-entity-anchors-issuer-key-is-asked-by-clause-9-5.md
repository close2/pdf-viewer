# 4195 — An end-entity anchor's issuer key is asked by TS 119 312 clause 9.5

Session 2440, a fix round. Status: **implemented**. Context: ADR 4160 (the issuer a listed
end-entity signer's revocation is asked through), ADR 2928 and ADR 3056 (clause 9.5 over a path's
and a token's keys), `doc/questions/A1172`; ETSI TS 119 312 clauses 9.4 and 9.5.

## Context

Where the signer's own certificate is the anchor, the path holds no certificate, so
`applicability::Asked::path` was empty and clause 9.5 asked about no authority's key. Yet ADR 4160
relies on one: the issuer the document carries, whose key the anchor's signature verifies under and
under which the CRL or OCSP response that decided the signer's status is verified.

## Decision

`applicability::Asked` gains `revocation_issuer`, filled from `Valid::revocation_issuer`. Where the
path is empty and an issuer is named, the report asks clause 9.5 over the pair *signer, issuer* —
the issuer in the place a path's first authority holds (`KeyRole::CertificationAuthority { position:
1 }`), its period running to the end of the signer's certificate it is relied on for, the pair
compared by clause 9.4, and a responder named about the signer certified by it as by any issuer.
`Valid::keys` and `Trust::Anchored::keys` keep their meaning, the path's own keys, and
`path_length` stays zero: the issuer is not on the path, it is only relied on.

## Consequences

An end-entity anchor whose issuer's key is weaker, or ends sooner, than the use made of it is said
so, as a path's authority would be. Test: `applicability/tests.rs`'s
`an_end_entity_anchors_issuer_key_is_asked_by_clause_9_5_in_the_report` (failed with the pair not
asked: no clause 9.5 issue), with the no-issuer control.
