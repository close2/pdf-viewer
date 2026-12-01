# 4197 — Revocation is fetched through the host's port, at the submissions level

Session 2440, a fix round. Status: **accepted, not built**. Context: ADR 4160 (nothing is
fetched), ADR 1291 and ADR 1728 (the one HTTP client and the policy copy's fetch), ADR 2882 (the
trusted lists' fetch), `doc/questions/A130`; `CLAUDE.md` principle 3; RFC 5280 sections 4.2.1.13
and 4.2.2.1; RFC 6960 section 4.1.1 and Appendix A.1.

## Context

A signer's status is asked only of the CRLs and OCSP responses the document holds. RFC 5280 names
where more can be had — a certificate's `cRLDistributionPoints` (section 4.2.1.13) and its
`authorityInfoAccess` `id-ad-ocsp` location (section 4.2.2.1) — and RFC 6960 Appendix A.1 lets an
OCSP request travel as a GET. Round 2440 was asked to add the route, or to stop and say so here if
the port could not carry it without widening the renderer's system calls.

## Decision

**The port carries it, and the renderer's system-call set does not change.** The fetch is the
host's, as the policy copy's and the trusted lists' are: `viewer_host::submit::fetch`, which checks
the scheme and the URL's host (A130's checks) before anything reaches the TLS stack, bounds the
time and the answer, and follows no redirect. An OCSP request goes as Appendix A.1's GET, so no new
method is needed. The confined worker is handed the bytes as a command, kept beside the document as
`notes::FetchedCopy` is and never written into it, and absorbed into `revocation::Material`, where
a fetched CRL or response is verified under its issuer's key exactly as a stored one is.

**The level is `Submissions`'**, as ADR 1728 and ADR 2882 argued for the same act class: a GET to a
certification authority tells it this signature is being validated here. A window asks for it with
a key, the question naming each URL, at `ask` by default; `refuse` sends nothing and `warn` says
afterwards that it was sent. A document never starts one.

## Consequences

Not built in round 2440, which took the two signature items and the flaky test first. The order:
1. `pdf-pki` reads `cRLDistributionPoints` and `authorityInfoAccess` (it sits under `pdf-syntax`,
   so this owes a counted launch);
2. `pdf-signature` names, per certificate on the path whose status is not good, its HTTP CRL and
   OCSP locations, and composes RFC 6960 section 4.1.1's request from the issuer's name and key;
3. `viewer-core`: a query for the focused document's locations, and a command handing back what
   was fetched, kept beside the document;
4. `viewer-host`: `may_fetch_revocation` at the `Submissions` level and the fetch through
   `submit::fetch`, on a thread of its own;
5. the window act in each toolkit host.
