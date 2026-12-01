# 4223 — An indirect or partitioned CRL is read under RFC 5280 section 6.3.3 whole

Session 2447. Status: **accepted**. Amends ADR 1067 section 4's first two reductions and ADR 4199's
third decision. Context: RFC 5280 sections 4.2.1.13, 5.2.5, 5.3.3 and 6.3.3.

## Context

ADR 1067 read revocation under section 6.3.3's assumed distribution point alone — no `reasons`, no
`cRLIssuer` — and left every list that states an issuing distribution point undetermined for any
certificate it did not name, on section 5.2.5's permission. ADR 4199 then named for a fetch only
the points that reduction reads. So an indirect CRL (a list another authority signs for the
certificate's issuer) and a CRL partitioned by reason were neither fetched nor read, and a list
whose scope plainly included the certificate still answered *unknown*.

## Decision

- **`pdf_pki::x509` reads what section 6.3.3 compares**: a distribution point's name in every
  form, its `reasons` bits and its `cRLIssuer` names; a CRL's `issuingDistributionPoint`; an
  entry's `certificateIssuer`. Names are compared by encoding, which sections 5.2.5 and 5.3.3
  require of both ends ("The identical encoding MUST be used").
- **Every point is tried against every list.** A document security store says of no list which
  point it came from, so `revocation` takes the certificate's own points and then the assumed one,
  and a list counts for the union of the reasons the points that take it give (steps (b), (d),
  (l)). Step (e) is an order of processing and has no effect on that union.
- **Partitions answer `Good` only together**: for each reason the latest list covering it, and the
  answer is issued at the oldest of those; coverage short of all reasons is
  `Undetermined::NotAllReasons`, never `Good` (ADR 1067 section 2).
- **Step (f) for an indirect list is a second path validation**: `trust` validates each
  certificate the document carries under the list issuer's name to the target's anchor alone, and
  takes it only where that path validated and its own status came out `Good`. The inner
  validation asks no indirect issuers of its own, so the recursion is one level and its steps
  count against the search's bound. Without such an issuer: `Undetermined::CrlIssuerNotValidated`.
- **Entries are attributed by section 5.3.3** in an indirect list: `certificateIssuer`'s
  `directoryName`, carried forward to the entries after it, defaulting to the list issuer.
- **`revocation::wanted` names every point**, indirect and partitioned included.

## What stays as it was

**Delta CRLs**: `use-deltas` is still false; §6.3.3 forces no touch, since (a)(2), (c), (h) and (i)
are each conditioned on it. A delta CRL's critical `deltaCRLIndicator` stays an unrecognised critical
extension. **`issuerAltName`** is not carried, so the assumed point is named by the issuer's
distinguished name alone and a list scoped to an alternative name alone is not taken.

## Consequences

A list whose scope includes the certificate now answers for it; a list whose scope excludes it says
`ScopedByDistributionPoint`; one whose `issuingDistributionPoint` will not read is
`Unreadable(ScopeUnreadable)`, read whatever its criticality. Each indirect list in a store costs
one path validation per prospective path of the target, none of it on the launch path.
