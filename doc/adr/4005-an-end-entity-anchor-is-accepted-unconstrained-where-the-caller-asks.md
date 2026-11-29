# 4005 — An end-entity certificate that is an anchor is accepted unconstrained where the caller asks

Session 2359, a clause round. Status: implemented. Rows: §12.8.3.4.5. Context: ADR 4003;
`doc/questions/A1171`; ETSI TS 119 172-4 V1.2.1 REQ-4.2-03 d) and NOTE 6; ETSI EN 319 102-1
V1.4.1 clause 5.2.6.4 step 1); RFC 5280 section 6.1.

## Context

REQ-4.2-03 d) says no constraint applies to an end-entity certificate representing a trust
anchor, and NOTE 6 reads it as EN 319 102-1 clause 5.2.6.4 step 1) always passing. That step
leaves acceptance of such a certificate to a policy or local configuration; RFC 5280's search,
which this tree's `trust::Search` is, closes a path only at an anchor that issued its topmost
certificate, so a list publishing the signer's own certificate as a `CA/QC` service's identity —
which TS 119 615 clause 4.3 already matches by subject and key — reached no path at all.

## Decision

`trust::PathInputs::end_entity_anchors` asks the question, `EndEntityAnchors::IssuersOnly` by
default. Under `Unconstrained`, a target whose subject and `subjectPublicKeyInfo` key are an
anchor's (RFC 5280 section 6.1.1 (d)'s two inputs) and whose `cA` is absent or false is anchored as
a path of no certificates: `length` 0, no keys, `Revocation::NotChecked` — nothing on the path to
ask about — which `Verdict::reached` does not hold against `RevocationMustBeGood` when the path is
empty. `determine` sets it for clause 4.2's validation, and `viewer_core::notes` sets it for the
listed run whose `Valid` the level is determined from; the run over the reader's own anchors keeps
the default, as step 1) b) leaves local configuration free.

## Consequences

A self-signed authority given as an anchor is unchanged (it is validated as its own issuer), and
an authority certificate that is an anchor is not affected. With no certificate on the path, TS 119
312's key assessment of REQ-4.5-01 h) has no path key to assess for such a signature; the anchor's
key is the signer's. Time-stamping units and responders listed directly are not yet asked through
this input.
