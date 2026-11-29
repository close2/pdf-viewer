# 4013 — The report states the freshness of the revocation information used

Session 2361, a clause round. Status: implemented. Rows: §12.8.3.4.5. Context: ADRs 3939, 4003;
ETSI TS 119 172-4 V1.2.1 REQ-4.5-01 i) and NOTE 4; ETSI EN 319 102-1 clauses 5.2.5.4 and 5.2.6.4.

## Context

V1.2.1 adds REQ-4.5-01 i): the report states the freshness value of the revocation status
information used to determine the signing certificate's status, with respect to the best signature
time. The report held the material's stated times (d) ii) 5)) but not which instance was used.

## Decision

- **The instance used** is the one EN 319 102-1 clause 5.2.6.4 step 4) chooses and
  `revocation::latest` already chose (ADR 3939). `revocation::status_within_issued` returns its
  issue instant (a CRL's `thisUpdate`, an OCSP `SingleResponse`'s `thisUpdate`, the instant clause
  5.2.5.4 step 2) compares), the path search keeps the target's, and it travels as
  `Trust::Anchored::revocation_issued`, `Anchored` and `Valid::revocation_issued` into
  `applicability::Asked`.
- **The value** is `Report::freshness`, the issue instant and the best signature time, with the
  signed distance between them: a reader can hold it against either rule set's maximum or NOTE 4's
  day after. `None`, said as such, where nothing decided.

## Consequences

Only the signing certificate's instance is carried; the freshness of the information about the
path's other certificates is not reported, which i) does not ask.
