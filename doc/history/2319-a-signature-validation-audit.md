# 2319 — A signature validation audit

A read-only round on main at `e775f4b21`, built nothing. It audited what binds to what in
`pdf-signature` and `pdf-pki` against ISO 32000-2 §12.8 and the held ETSI texts (EN 319 102-1,
TS 119 172-4 V1.1.1 and V1.2.1, EN 319 122-1, TS 119 312) and RFC 5280. The review is
`doc/reviews/2319-signature-audit.md`, and its findings are in
`doc/reviews/2319-signature-audit/findings.json`: 13 findings, 4 high, 4 medium and 5 low.

- **The most serious** are G01, G03, G04 and G06:
  - **G01.** A `/DocMDP` change Table 257 says "shall invalidate" does not stop the word *valid*,
    nor the QES sentence.
  - **G03.** A `/ByteRange` leaving out bytes other than its value, or stopping short of a revision,
    does not stop the word either.
  - **G04.** Revocation takes the first answer in the document's order, not the latest issued that
    EN 319 102-1 clause 5.2.6.4 requires. A `good` response listed first hides a revoking CRL.
  - **G06.** The EU level follows TS 119 172-4 V1.1.1, while the tree holds V1.2.1. That version's
    REQ-4.2-03 h) would refuse QES to a signature with no signing-certificate reference.
- **Also**:
  - **G02.** FieldMDP's comparison has no caller.
  - **G05.** An unclassified change at `/P` 2 and 3 is "unrankable", against its own comment.
  - **G07.** A certificate on hold is said as revoked.
  - **G08.** A non-critical IDP is ignored.
  - **G09.** There is no cryptographic constraint.
  - **G10.** The signer's `keyUsage` is unread.
  - **G11.** Two VRI sentences carry embedded spaces.
  - **G12.** A VRI's key is never computed.
  - **G13.** No baseline level is reported.
- **What holds**: the `/ByteRange` arithmetic, the digest and ESS bindings, RFC 5280 section 6.1,
  past validation, OCSP's CertID and responder checks, the timestamp imprints and chain, and the
  rule that a locally valid path has no level.

Four censuses and an inventory of earlier signature findings (reviews 2038, 2128, 2312, 2313) went to
Sonnet subagents. Every flag that became a finding was re-read here, and three were dropped as
permitted by the held texts. Q1171 and Q1172 are asked.

**Gates.** None ran: the brief made this round read-only, with no `cargo` command of any kind,
because disk is the machine's limit and the lane has no build directory. The round changed
documentation only. No gate ran (0 of 0).
