# 4199 — A certificate's revocation locations are read beside the chain, and named where its status is not good

Session 2441. Status: **accepted**. Context: ADR 4197 (the route, steps 1 and 2), ADR 2724 (the
extensions carried undecoded), RFC 5280 sections 4.2.1.13 and 4.2.2.1.

## Context

ADR 4197 has a host fetch a signer's status from where its certificate says it is published. Two
extensions say where: `cRLDistributionPoints` (section 4.2.1.13) and `authorityInfoAccess`'s
`id-ad-ocsp` (section 4.2.2.1). `pdf-pki` sits under `pdf-syntax`, so whatever it reads is paid for
by every certificate parse, and a certificate parse is not on the launch path but is on every
signature report.

## Decision

- **`pdf_pki::x509::Extensions` carries both as undecoded slices**, as it carries `qcStatements`, and
  `x509::distribution_points` and `x509::access_descriptions` decode them only when asked. Reading an
  extension is not recognising it: neither decides anything about a path, so a critical one still
  lands in `unrecognised_critical` (section 4.2.2.1: "Conforming CAs MUST mark this extension as
  non-critical"). Each list stops at `MAX_LOCATIONS` (16): the remainder are more places to ask,
  not part of an answer.
- **`pdf_signature::trust` names locations during the walk it already makes.** For each
  certificate on the path that validated whose section 6.1.3 (a)(3) answer is not `Good` — or for
  every certificate where no material was supplied — `revocation::wanted::of` reads both
  extensions and `Validation::wanted` carries the result; a `Good` certificate costs nothing.
  `Signature::revocation_wanted` is `trust_beside`'s path under no further input.
- **Only the points the reduction can read are named**: a distribution point with no `reasons` and
  no `cRLIssuer`, the two conditions under which `revocation`'s assumed distribution point (section
  6.3.3's "a DP with both the reasons and the cRLIssuer fields omitted") takes a CRL at all, and
  only `http`/`https` URIs, the schemes the host's one client speaks.
- **Not named**: a target accepted as its own anchor (`EndEntityAnchors::Current`), whose status is
  asked through an issuer outside the path; and nothing where no anchor was supplied, since no
  verdict rests on a status then.

## Consequences

A wrongly read location costs a fetch whose answer verifies nothing; it never changes a status. An
indirect CRL (`cRLIssuer` present) is not fetched, because nothing here would read it.
