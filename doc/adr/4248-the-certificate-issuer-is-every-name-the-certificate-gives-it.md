# 4248 — "The certificate issuer" is every name the certificate gives it

Session 2453. Status: **accepted**. Amends ADR 4223's "What stays as it was" on `issuerAltName`.
Context: RFC 5280 sections 4.2.1.7, 5.3.3 and 6.3.3.

## Context

ADR 4223 named section 6.3.3's assumed distribution point by the issuer's distinguished name alone
and attributed an indirect list's entries by the `directoryName` of `certificateIssuer` alone. The
clause says otherwise in both places. The assumed point: "the sequence of names in fullName is
generated from the certificate issuer field as well as the certificate issuerAltName extension".
The attribution, section 5.3.3: the extension "includes one or more names from the issuer field
and/or issuer alternative name extension of the certificate that corresponds to the CRL entry".

## Decision

- `pdf_pki::x509::Extensions` carries `issuerAltName` undecoded beside the chain, as it carries
  `cRLDistributionPoints`: section 4.2.1.7 says "Issuer alternative names are not processed as part
  of the certification path validation algorithm", so a critical one is still an unrecognised
  critical extension and path validation is unchanged.
- `revocation::Scope` carries it; the assumed point's `fullName` is the distinguished name followed
  by every name `issuerAltName` states, and `CertificateList::entry_named` takes an entry as the
  certificate issuer's where any name of its `certificateIssuer` is the distinguished name or one of
  those. Names are compared by encoding, as ADR 4223 compares them.
- An entry naming the issuer by an alternative name alone omits the distinguished name a conforming
  issuer "MUST include", and is still read as naming it: the other reading makes a revoked
  certificate good. An `issuerAltName` that will not read names nobody, leaving the distinguished
  name, which every conforming `certificateIssuer` carries.

## Consequences

A list whose issuing distribution point names its issuer by an alternative name now answers under
the assumed point; an indirect list's entries naming an alias now revoke. Both widen what is read,
never what is good: no list is taken that was refused before except where its scope names the
certificate's own issuer.
