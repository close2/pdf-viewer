# 4249 — Delta CRLs are not applied: `use-deltas` is the relying party's input, and it is false

Session 2453. Status: **accepted**. Context: ADR 1067, ADR 4223 ("What stays as it was"), RFC 5280
sections 5.2.4, 5.2.6, 6.3, 6.3.1 and 6.3.3; ETSI EN 319 122-1 clause 5.5.3.

## The clause's words

Section 6.3.1 lists the algorithm's two inputs, the second: "(b) use-deltas: This boolean input
determines whether delta CRLs are applied to CRLs." Every step that reads a delta CRL is conditioned
on it: (a)(1)(i) and (ii) "If use-deltas is set", (a)(2) "use-deltas is set, and either the
certificate or the CRL contains the freshest CRL extension", (c) "If use-deltas is set, verify the
issuer and scope of the delta CRL", (h) and (i) "If use-deltas is set". Section 6.3: "Any algorithm
may be used by a particular implementation so long as it derives the correct result", and the
result with `use-deltas` false is the algorithm's own.

## Who would set it

Nothing this program reads. ISO 32000-2 §12.8.4 names CRLs and never delta CRLs. ETSI EN 319 122-1
speaks of them only to a producer: "In the case that the validation data contains a Delta CRL, then
the whole set of CRLs shall be included to provide a complete revocation list" (clause 5.5.3) —
so validation data that carries a delta is to carry the complete list it amends. No host setting exists for it, and none is
added: a reader has no use for the switch that the material does not already decide.

## Decision

`use-deltas` is false. A delta CRL's critical `deltaCRLIndicator` is an unrecognised critical
extension, so the delta still revokes what it names (section 5.2.5's rule bears on certificates
*not* listed) and says nothing of the rest; the complete list answers for those.

## What this costs, stated

Against a reading with `use-deltas` set, two answers differ, both toward *not good*: a certificate
on hold in the complete list and released by `removeFromCRL` in a current delta stays held
(steps (i) and (k) would release it); and a complete list past its `nextUpdate` with a current delta
is stale (step (a)(1)(i) would take the pair). Neither ever reports a revoked certificate good.

## Reopening

A document whose verdict differs for the first reason, or a host that asks to apply deltas, is the
trigger; building it is section 5.2.4's base number check, steps (c), (h) and (i), and section
5.2.6's `freshestCRL` locations for a fetch.
