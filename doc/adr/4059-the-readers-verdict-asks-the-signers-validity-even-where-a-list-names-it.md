# 4059 — The reader's verdict asks the signer's validity even where a list names it

Session 2405, a fix round. Status: **implemented**. Context: review 2388 Y11; ADR 4005 (an
end-entity anchor accepted unconstrained where the caller asks); ADR 4003; ETSI TS 119 172-4
V1.2.1 REQ-4.2-03 c) i) and d); ETSI EN 319 102-1 V1.4.1 clause 5.2.6.4 step 1); ISO 32000-2
§12.8.3.4.5 (b); RFC 5280 section 6.1.3 (a)(2).

## Context

Round 2359 set `EndEntityAnchors::Unconstrained` for the EU validation `level::determine` runs
and also for the listed run whose verdict the reader is shown, and `Verdict::reached` waived
`RevocationMustBeGood` on a path of no certificates. A signer whose own certificate a list
publishes as a `CA/QC` identity was therefore called valid after it expired, and under a host
that required good revocation, with neither asked.

## Decision

REQ-4.2-03 d) is a constraint of clause 4.2's validation, and it stays where that validation runs:
`determine` keeps `Unconstrained`, and passes `UnknownRevocationAccepted` for a path of no
certificates — no status is owed to a target d) holds to no constraint — and
`RevocationMustBeGood` otherwise. The reader's verdict is §12.8.3.4.5 (b)'s RFC 5280 validation:
its listed run uses the new `EndEntityAnchors::Current`, which accepts the end-entity anchor as a
path of no certificates only where it is current at the best signature time and refuses it
otherwise with `PathRefusal::NotCurrent`, and `Verdict::reached` no longer waives a required
status for an empty path.

## Consequences

The signer's revocation on such a path is `NotChecked`: no issuer's key is on it to verify a list
or a response with. So under the default `RevocationMustBeGood` a listed end-entity signer is not
called valid and has no level said; under `UnknownRevocationAccepted` it is valid with its
status named as unchecked, and `determine` gives the level as before. Asking the signer's
revocation through an issuer found in the document's own certificates is not built.
