# 2499 — The signature parsers audited for what a hostile signature can make them do

2026-12-03, worked in the worktree `pdf-viewer-audit`, on main at `e15592696`. This is a read-only
audit. It covers the DER and ASN.1 readers in `pdf-pki` and `pdf-signature`, the `/DSS` and VRI
readers, the path search, and the XML reader that trusted lists, policies and SAML assertions
share. It was read against CLAUDE.md principle 3 and against RFC 5280, RFC 6960, X.690 and XML
Namespaces 1.0.

Review: `doc/reviews/2499-signature-parsers-hostile-signature-audit.md`. Findings:
`doc/reviews/2499-signature-parsers-hostile-signature-audit/findings.json` (`2499-G01` to `G10`:
5 high, 2 medium, 3 low), filed under review 2498's shapes. The high ones:

- the path search charges a step only when an anchor matches, so 64 same-named certificates make
  about 4.4 x 10^12 nodes. It runs in the host after page one, which corrects 2313-S05's premise;
- each `/DSS` and VRI stream is decoded once per reference, past a 4 MiB cache, and every decode is
  held;
- each store stream is decoded up to 1 GiB, where the DER reader uses 2 MiB;
- the stored certificates are re-parsed and compared pairwise by their bytes for every validation;
- the XML reader copies one namespace URI into every element. A policy stored in the signature
  turns 256 KiB into about 1.8 GiB.

What holds: the DER reader's lengths, depth and indefinite-length scan, the per-structure counts,
the key-size caps, and the XML reader's refusal of a document type declaration.

Two Sonnet censuses were run: one of loops, allocations and recursion over ASN.1, and one of the
callers of `pdf-signature` and their triggers. Their leads were re-read before filing. Findings
from 2307, 2313, 2319, 2366, 2468 and 2498 were not re-filed.

No question was filed. No ledger row moved.

**Gates.** None ran. The brief makes this round read-only with no `cargo` command of any kind, and
it changed no code. No gate ran (0 of 0).
