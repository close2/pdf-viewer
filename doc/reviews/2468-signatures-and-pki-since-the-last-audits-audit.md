# 2468 — Signatures and the PKI audited since the last audits

This is a read-only audit of main at `be04d56d0`. It built nothing and ran no gate. I worked in the
worktree `pdf-viewer-audit`.

The question is what changed in `pdf-signature` and `pdf-pki` since `a9e3fe024`: about 4,400 added
lines over nine commits, ADRs 4011 to 4013, 4058 to 4063, 4159 and 4160, 4195 to 4202, 4215,
4216, 4223 and 4247 to 4249. The parts of `viewer-core`, `viewer-host` and `viewer-ui` that carry
the new fetch were read too. The code was read the way a verifier facing a hostile signer and a
hostile network would read it. The priorities were a signature reported as more valid than its
evidence, an unbounded fetch, and a parse that trusts a length. The evidence is the code, RFC 5280,
RFC 6960 and ETSI EN 319 102-1 V1.4.1. Each finding names the failing test a fix round writes first.
The findings of reviews 2307 to 2398 that touch these crates (2313-S03 to S09, 2319-G01 to G13,
2387-Y02 and Y30 to Y33, 2388-Y09 to Y12) were checked so that none is filed again.

The findings are in `doc/reviews/2468-signatures-and-pki-since-the-last-audits-audit/findings.json`,
ids `2468-S01` to `2468-S10`: **10 findings: 1 high, 3 medium and 6 low.**

## The findings

| id | severity | one line |
|---|---|---|
| S01 | high | A CRL or an OCSP response issued after the certificate expired, which does not name it, answers Good. RFC 5280 section 3.3 lets an issuer drop the entry of an expired certificate, and EN 319 102-1 5.6.2.2.4 NOTE 3 puts such data out of scope unless the CA says otherwise. Shift+R now fetches exactly such lists. |
| S02 | medium | A critical CRL entry extension this reader does not process is ignored, so the list still answers Good for every certificate it does not list. RFC 5280 section 5.3 says such a list MUST NOT be used. |
| S03 | medium | The save writes every 2xx body a host fetched into `/DSS` (an HTML page, a malformed response, a forged list) with no check that it reads as a CRL or a response. It writes caIssuers certificates that validated under no anchor too. |
| S04 | medium | The number of fetches has no bound and no deduplication. A document's own unverified indirect lists can name thousands of caIssuers URLs, and each becomes a thread with a 64 MiB allowance. |
| S05 | low | The fetch question says that every location is named by "the certificates". Some are named by an unverified CRL that the document carries. |
| S06 | low | An end-entity anchor's issuer (ADR 4160) is admitted on the validity, `cA` and key usage of a certificate whose own signature nothing checks, and the issuer's own status is never asked. |
| S07 | low | The delta CRL decline never raises a verdict. It is reported only when nothing else answers, and then as a bare object identifier. |
| S08 | low | The report's revocation times leave out indirect lists and issuer alternative names, so a certificate an indirect list revoked has no revocation time. |
| S09 | low | `ReasonFlags::read` reads the padding bits that the unused-bit count excludes as reasons. A partition can then look wider than it is. |
| S10 | low | The OCSP request test takes its expected `CertID` values from OpenSSL's request rather than from RFC 6960 section 4.1.1's named inputs. |

**What a hostile party can do today.** S01 needs no hostile party. It needs a time-stamped signature
whose signer certificate has since expired and was revoked, a CA that tidied its list, and a reader
who presses Shift+R. The signature then reads valid on a CRL fetched today. S04 lets a document
whose signer's validated certificate names an indirect distribution point make the host start an
unbounded number of fetches at the `send` and `warn` levels. S03 lets whoever answers a plain-http
location write bytes into the reader's file when the reader saves.

## The brief's list, item by item

- **Path building and revocation.** The section 6.3.3 rewrite reads correctly:
  - (b)(1) requires `indirectCRL` for a `cRLIssuer` point.
  - (b)(2)(i) appends a relative name to the CRL issuer's name, which (b)(1) has just matched.
  - (d) and (l) are a union over the taking points. A partition answers Good only when every
    reason is covered, issued at the oldest of the latest lists.
  - (f) for an indirect list validates the signer to the same anchor, one level deep, with its own
    status Good and `cRLSign`.
  - (j) attributes the entries of an indirect list by section 5.3.3, carrying the issuer forward.

  The scoped fixtures' expectations follow from those steps. The gaps are what a list's silence
  covers (S01, S02).
- **An indirect list's signer fetched through the list's AIA.** What comes back is only a
  candidate, and ADR 4223's rule decides it. That holds: a certificate that validates under no
  anchor changes no status. The location itself comes from an unverified list (S04, S05).
- **`issuerAltName` matching.** It follows sections 4.2.1.7, 5.3.3 and the assumed point's
  `fullName`. Names are compared by encoding, and an unreadable `issuerAltName` names nobody.
- **Delta CRLs declined.** Never silently *valid*: ADR 4249's two differences both go toward
  not good, and a delta's entries still revoke. The decline is mostly unsaid (S07).
- **Every fetch bounded, and only where the person allowed it.** Each fetch has a size limit
  (64 MiB), a time limit (one minute overall) and no redirect, and the host is checked before TLS.
  A fetch starts only from Shift+R, at the `Submissions` level, `ask` by default, and a document
  never starts one. The count has no bound (S04), and the question misstates where a location came
  from (S05).
- **Time.** Freshness is consistent across stored and fetched material (`Issuance`, `Basis`,
  `nextUpdate` against the asked instant). The `Freshness` report item measures the deciding
  instance against the best signature time, as REQ-4.5-01 i) asks. What is missing is the
  certificate's own expiry against the evidence's issuance (S01).
- **Result levels never raised by a missing input.** `under_suites` and `under_policy` can only
  withhold. `Revocation::NotChecked` on a path of no certificates is now reserved under
  `RevocationMustBeGood`. `level::determine` accepts unknown only on REQ-4.2-03 d)'s path of none,
  which is 2388-Y11's ground and is not filed again. A suite with no assessment (`report.security`
  is `None`) leaves `Valid` as it was. Whether any `Valid` can reach that without a suite was not
  followed further, and is not filed.
- **Trust anchors and trusted lists only from the host.** The store's `/Certs` and fetched
  certificates enter only as path candidates (`with_stored`, `candidates`), carried certificates
  first. Nothing in the range makes a document's certificate an anchor. S06 is the one place
  where a document's certificate decides more than its key.
- **The DER parsers' bounds.** `locations.rs` caps points, names and access descriptions at
  `MAX_LOCATIONS` and refuses trailing data. `certificates_only` caps at `MAX_CERTIFICATES`. The CRL
  walk keeps `MAX_EXTENSIONS` and `MAX_REVOKED_ENTRIES`. The one parse that trusts its input is S09.
- **Tests' expected values.** The scoped and alternative-name tests derive their expected values
  from the RFC steps their comments quote, over fixtures generated by `generate.py`. The exception
  is S10.

## Fix groups, in order

1. `silence-in-scope`: S01, then S02. S01 is the only finding that reports a signature more valid
   than its evidence.
2. `fetch-count-and-provenance`: S04, then S05.
3. `store-holds-what-was-read`: S03.
4. `anchor-issuer`: S06, an ADR choice between verifying the issuer and saying the limit.
5. `reporting`: S07, S08.
6. `parsers-and-tests`: S09, S10.

## Read and not read

Read: the whole non-test diff of `revocation.rs`, `revocation/wanted.rs`, `trust.rs`,
`store_update.rs`, `cms.rs`, `x509.rs`, `verdict.rs`, `verdict/applicability.rs`,
`verdict/applicability/ts_119_312.rs`, `verdict/level.rs`, `trusted_list.rs` and
`trusted_list/determination.rs`. Read in part: `locations.rs` (ReasonFlags, points, the
issuing distribution point, names, access descriptions) and `signature.rs` (`trust_beside`,
`with_stored`, `certification`, `usage_rights_signatures`). In the viewer crates: `viewer-host`'s
`revocation_fetch.rs` and the submitter's bounds, `viewer-ui`'s fetch dispatch, and `viewer-core`'s
`merge_wanted`, `fetched_material`, `candidates`, `revocation_material`, `with_fetched_store` and
the verdict composition. Tests: `scoped_tests.rs` in full, `wanted/tests.rs` in part. ADRs 4160,
4197, 4215, 4223, 4247, 4248 and 4249. RFC 5280 sections 3.3, 5.2, 5.3 and 6.3.3; RFC 6960 section
4.4.4; EN 319 102-1 5.2.6.4 and 5.6.2.2.4.

Not read: `alternative_tests.rs`, `level/tests.rs`, `verdict/tests.rs`, `store_update/tests.rs`,
`locations/tests.rs`, `viewer-ffi`'s `revocation_tests.rs` and the `viewer-confined` encoding of
the three location lists. Also not read: the `/UR3` revision walk's cost beyond its comment, ETSI
TS 119 312's tables, and ADRs 4011 to 4013, 4058 to 4063, 4195, 4196 and 4198 to 4202 beyond
their titles and what the code cites.
