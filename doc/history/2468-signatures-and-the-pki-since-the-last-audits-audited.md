# 2468 — Signatures and the PKI audited since the last audits

2026-12-02, worktree `pdf-viewer-audit`, on main at `be04d56d0`. This was a read-only audit of what
changed in `pdf-signature` and `pdf-pki` since `a9e3fe024`: indirect and partitioned CRLs, an
indirect list's signer fetched through the list's AIA, `issuerAltName` matching, the delta CRL
decline, the fetch through the host's port, and the store's update after a save. Review:
`doc/reviews/2468-signatures-and-pki-since-the-last-audits-audit.md`, with findings `2468-S01` to
`S10` (1 high, 3 medium, 6 low).

- **S01 (high).** A CRL or an OCSP response issued after the certificate expired, which does not
  name it, answers Good. RFC 5280 section 3.3 lets the issuer drop the entry, and EN 319 102-1
  5.6.2.2.4 NOTE 3 puts such data out of scope. Shift+R fetches exactly such lists.
- **S02.** A critical CRL entry extension is ignored. RFC 5280 section 5.3 says the list MUST NOT
  be used.
- **S03.** The save writes every fetched 2xx body into `/DSS`, read or not.
- **S04.** The number of fetches is unbounded, and a document's unverified indirect lists can make
  it large.
- **S05 to S10.** The fetch question misstates where locations come from. An anchor's issuer is
  admitted on fields nothing verified. The delta decline is unsaid. Revocation times leave out
  indirect lists. The padding bits of a `ReasonFlags` are read as reasons. One test takes its
  expected value from OpenSSL.

The section 6.3.3 rewrite itself (steps (b), (d), (f), (j) and (l)) reads correctly, and nothing in
the range makes a document's certificate an anchor or lets a missing input raise a verdict.

Nothing was fixed. No owner question was asked.

Ledger: no row moves; no code changed.

**Gates.** None ran. The brief forbids every `cargo` command in this round, and the round changed
no code: it added one review, its findings file and this record. No gate ran (0 of 0).
