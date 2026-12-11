# 2815 — A source's amendment identifier goes with the claim, and three outright classes held to their clauses

2026-12-11, `pdf-viewer-lane4`, branch `round-2815` (`main` after 2810), the PDF/A converter lane.
ADRs 6725 and 6726; ADRs 6727 to 6732 and Q2316 unused.

- **The amendment claim** (ADR 6725). ISO 19005-2 section 6.6.4 has `pdfaid:amd` and `pdfaid:corr`
  name the version of the part a file conforms to; part 4's Table 2 states neither. A conversion to
  another part or level writes a claim of its own, checked against the part as `pdf_archive` reads
  it, so the source's identifiers do not cross; where the source already makes the target's claim
  they stay, even under an appended record. The converter already did this (the schema is
  restated only where an identification row fails, and the restatement cuts the namespace whole);
  `prepare_metadata`'s comment now says why. Five tests in `tests/archive/amendment_claims.rs`,
  which passed on first run since they pin standing behaviour; veraPDF 1.30.3 finds all eight
  outputs compliant at their flavour.
- **Three outright classes** (ADR 6726). The sources round 2756's reports show each stopping
  alone, 33 in all, converted again at 2b and 4: `cid-system-info-agrees-with-the-cmap` (12, every
  one a collection this reader reads), `cid-to-gid-map-present` (10; two conversions now written,
  the rest an absent entry under PDF 2.0 or a stated name of another spelling) and
  `font-programs-embedded` (11; one written, two stopped elsewhere now, the rest four sentences).
  All refuse by the clause; nothing moves. New tests: a stated `/identity` or `/NoIdentity` map
  refused at both parts, and an unembedded composite font beside extractable text refused at both.
- No class is logged or mapped, so no fixture census is owed. **Ledger:** no row moved. No owner
  audit file edited.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-archive-convert -p pdf-transform -p
quorra-transform -p viewer-ffi -p viewer-host`, with fuzz, the gates worker, `archive_corpus`, the
validator's `corpus`, the pack tests and the invoice with its veraPDF. The first run's conformance
was 100, one of 540: the PDF/A walk's Stages 2, 3 and 5 depend on `metadata.rs`. Each was re-read
whole, holds nothing the comment changes, and is stamped. On the final source: fmt 0,
clippy 0, bins 0, windows 0, nextest 0, doc 0, conformance 0, fuzz 0, bins_gates 0,
archive_corpus 0, archive_validator_corpus 0, pack 0, invoice 0, invoice_report 0,
invoice_verapdf 0; nextest's failures equal `expected-failures-current.json`'s (none).

**Left, in order.** (1) A fresh full census with `--report=json` kept: round 2756's reports predate
every converter change since. (2) `graphics/separations-of-one-name-agree` and
`graphics/device-cmyk-needs-a-default-a-blending-space-or-a-cmyk-output-intent`, re-read by
the clause.
