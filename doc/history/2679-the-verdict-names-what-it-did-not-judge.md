# 2679 — The verdict names what it did not judge, and the signature value is judged as DER

2026-12-09, `pdf-viewer-lane5` on branch `round-2679` (6efa2ad21, `main`). The PDF/A validator lane.

- **2320-L11, premise held**: the font-program, ICC-edition, destination-profile and
  XMP-serialisation rows are still `Unchecked`, and the converter's report lists them as rows, not
  as this file's objects. The rows stay unchecked for their stated reasons (texts not held, no
  format validator). `pdf_archive::unjudged(document, &report)` now names, per such row, the
  objects of the file it did not judge, through the bounded `Named`; a test holds every entry to a
  row that is still unchecked (ADR 5637). The converter's intersection with what it wrote is lane
  4's module and is left there.
- **The DER row**: `signatures/signature-is-a-single-signer-cms-object` is implemented. Its reason
  said strict DER needed a reader change; `pdf_pki::der::is_canonical` already existed and is what
  the row uses, with the CMS parse for *PKCS#7* and the signer count and `signer_certificate` (now
  public) for the rest (ADR 5638). Tests from a one-signer `openssl cms` vector spliced into one
  departure each: indefinite and non-minimal lengths (X.690 10.1), two signers, no certificate, a
  PKCS #1 octet string, bytes after the object; zero padding passes. The converter answers it as
  the digest row: value removed, the assertion the loss (one remedy row in lane 4's decision table,
  added because the census ratchet treats an unanswered row as a regression and two signed-source
  conversions stopped converting without it).
- **Left unchecked, each for its reason**: `signature-object-conforms-to-pkcs7` (RFC 2315 not
  held), `revocation-information-is-a-signed-attribute` (no identifier named), `pades-profile`
  (ISO 14533-3 not held).
- **2312-A11**: the six ordinal-session comments in the two manifests are current reasons now.
- **Corpus** (`-p pdf-archive --test corpus --ignored`): missed 0, over 0 after the change.
- **Ledger**: no ISO 32000-2 clause's code changed; no row moved. No owner audit file edited.

**Gates.** `final.sh` over `-p pdf-archive -p pdf-signature -p pdf-transform`, stamp equal at both
ends: fmt 0, clippy `-D warnings` 0, pdf-sandbox bins 0, nextest 0 (2810 passed, 39 skipped;
`audit-diff.py`: failed 0, expected 0), rustdoc 0, fuzz check 0, pdf-archive corpus 0 (missed 0,
over 0), pdf-transform archive_corpus 0 (8 passed); conformance 100 for this paragraph's absence
(`records::every_record_since_the_rule_states_its_gates`), then re-run once it was written. Stages
added to the template: fuzz (public items added) and the two archive corpora the kind names.

**Left, in order.** (1) Lane 4: `writer_unchecked` from `pdf_archive::unjudged` in the conversion
report. (2) The other open validator findings of the queue.
