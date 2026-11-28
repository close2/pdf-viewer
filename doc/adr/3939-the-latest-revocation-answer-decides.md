# 3939 — The latest issued revocation answer decides, and a hold is not a revocation

Session 2323. Status: **accepted**. Context: review 2319 G04, G07, G08; review 2313 S03; ADR 1067;
ETSI EN 319 102-1 V1.4.1 clause 5.2.6.4; RFC 5280 sections 5.2.5, 5.3.1.

## Decision

- **G04.** `revocation::answer` asks every OCSP response and CRL about a certificate and
  `decide`/`latest` choose: the latest issued instance (EN 319 102-1 clause 5.2.6.4 step 4): "the
  SVA shall use the latest issued instance that is known to contain revocation status
  information"), measured by `thisUpdate` for both kinds — a CRL's issue date and the instant a
  response says its status was known correct. One rule comes first: a revocation for any reason
  but `certificateHold` stands whatever was issued after it, because RFC 5280 section 5.3.1 makes
  the hold the one reversible reason, so a later good answer contradicts its issuer rather than
  lifting anything. Equal instants rank revoked above hold above good. The answer no longer
  depends on the order the document listed its material.
- **G07.** A hold that decides is `Revocation::Unknown { why: Undetermined::OnHold { since } }`:
  step 4) c)'s INDETERMINATE/TRY_LATER with the suspension time. `Verdict::reached` reserves on it
  whatever the host's `Acceptance` says, because `Acceptance` is about material that answers
  nothing and a hold is the material answering.
- **G08.** A CRL's `issuingDistributionPoint` is reported whatever its criticality
  (`Undetermined::ScopedByDistributionPoint`): section 5.2.5 requires it critical, and an issuer
  that marked it otherwise has still scoped its list.
- **S03.** `Material::read` reads each item once by its bytes, per kind, and `absorb` adds no item
  already held, so a store naming one list 1 024 times costs one verification per question.

## Cost

No per-document budget for distinct lists is added; deduplication answers the stated trigger, and
1 024 distinct lists each verified per question remain bounded only by `MAX_REVOKED_ENTRIES` and
the array caps. A hold after a proven best signature time is still reserved: clause 5.5.4's
treatment of a suspended certificate is not read here.
