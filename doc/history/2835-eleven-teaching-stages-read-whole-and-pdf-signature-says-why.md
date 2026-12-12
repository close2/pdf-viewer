# 2835 — Eleven teaching stages read whole, and pdf-signature and pdf-transform say why

2026-12-12, `pdf-viewer-lane6`, branch `round-2835` (`main` after 2830). The audit lane: round
2830's keyword-stamped stages, and review 2315-E15's `pdf-signature` and `pdf-transform` remainder.

- **The eleven stages, each read whole against `main`.** Page 7: three sentences were untrue — page
  one's read is `viewer/anticipation.rs`, not `read_ahead.rs`; the flag is `--cpu`, not
  `--processor`; a page zoomed past its window is answered `Rendered::Listed` (`oversize.rs`, ADR
  1892) — corrected, the note lists both files. Copy 2: the `BDC` arm hands the list to
  `begin_marked_properties`, which reads it; corrected. Form whole/2/3/4/6, copy whole/3/5 and
  signature 5 stand as written. All eleven re-stamped.
- **pdf-signature's 110 `|_|` sites** (ADR 6885): 96 carry their cause — `Der`/`Encoding` beside
  each reading error's `Malformed`, `Unverified::{NotComputed, Stopped}` from the arithmetic
  certificates, CRLs and OCSP responses share (so a signature shorter than its modulus no longer
  reads as an algorithm not computed), `X509Error`, `CmsError`, `ParseIntError`, `Utf8Error`; seven
  of the 96 went with `revocation.rs`'s duplicate `verify`, three name `policies::TooLarge` as
  their pattern, two rename only `Malformed` and pass the rest. 14 stay: seven counts, four slice
  widths, three of the `signature` crate's opaque error, each saying so. Beside them,
  `attribute_certificate`'s `member` and two `let Ok(..) else` in `timestamp.rs` carry theirs too.
- **pdf-transform's 14**: six carry (`AssemblyError` after the numbering sentence, a broker answer's
  `Utf8Error`); a password not UTF-8 stays uniform (the secret's); seven counts and widths stay.
- **Tests**: the verify refusal both ways (`certificate_signature`), a truncated encoding in names,
  policies, DSA, PSS and qcStatements, and the CRL scope test now names `MalformedLocations`.
- **Stages my edits reached**: signature 1–4 and its whole walk rest on the changed files; re-read
  whole — stage 3 now names `certificate_signature.rs::verify` as the one arithmetic, path and
  revocation, and lists the file — and stamped.

Ledger: no row moved (error plumbing under reviewed rows). `expected-failures-current.json`
unchanged (empty). No owner audit file edited. Q2336 unused; ADRs 6886 to 6892 unused.

**Gates.** `final.sh` (`-p pdf-signature pdf-transform quorra-transform pdf-vfs pdf-vfs-ffi
pdf-fuse pdf-archive-convert viewer-core viewer-confined`, with `audit-diff` and `fuzz`), one run on
the final source (stamp `a8aff82df9e55e21`): fmt 0, clippy 0, bins 0, windows 0, nextest 0 (3673 of
3673), audit-diff 0 (failed 0, expected 0), doc 0, fuzz 0; conf 100 on this paragraph's placeholder
alone (539 of 540), so `cargo nextest run -p conformance` was run again on this record: 0 (540 of 540).

**Left, in order.** (1) Q2326's answer, then C07. (2) Q2312's answer, then `quorra-print`'s list.
(3) A document opened after launch is prepared nowhere; whether the windows should is unasked.
(4) Q2302's answer, then ADR 6614's switches. (5) `viewer-core`'s `signer_sentence` prints
`names::Unreadable` with `{:?}`; it has a `Display` now.
