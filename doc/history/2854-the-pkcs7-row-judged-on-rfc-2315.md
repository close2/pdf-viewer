# 2854 — The PKCS #7 row judged on RFC 2315, and a bare CFF's unencoded code read on #5176

Lane 5, in `pdf-viewer-lane5`, branch `round-2854` from `main` at `c34601bfd`. Q2310's suggested order, items 1 and 2,
on the texts A2310 fetched.

**PKCS #7 (ADR 7037).** RFC 2315's `SignedData` compared member by member with the RFC 5652 one
`pdf_signature::cms` reads; `crates/pdf-archive/src/table/interaction/pkcs7.rs` reads the value positionally on RFC
2315's grammar and reports what the older object forbids — versions other than 1 (`SignedData`, `SignerInfo`), the
`subjectKeyIdentifier` choice, attribute and `other` certificates, `other` revocation information, an `OCTET STRING`
as a section 14 type's content — with section 9.2's attribute rules, section 3's one-or-more values, and section
9.4's digest-encryption: ECDSA, DSA, EdDSA and RSASSA-PSS signers are reported. That last is a reading of a process
clause; Q2355 asks the owner, the row built with the suggested yes. Eight tests, each expected value citing its
section; the unmodified ECDSA vector `cms` parses departs, the same vector with an RSA identifier meets. The row
`signatures/signature-object-conforms-to-pkcs7` is `Implemented`; the converter answers it as the single-signer row
(`signature-assertion`); `editions.rs` gains its reading; `doc/pdfa-remedies.md` moves it to the table.

**Bare CFF (ADR 7038).** #5176 sections 11 and 12 make glyph 0 unencoded by definition and every glyph no encoding
specifies unencoded, so a code a bare CFF's own encoding leaves without a glyph names none: ADR 6678's passed-over
case, now derived. No behaviour changed; `widths_agree_with_the_program`'s comment says so. Left: a `/Differences`
`.notdef` in a bare CFF, which needs `pdf-font` to tell the PDF encoding's name from the program's.

**Texts.** `doc/third-party-data.md` catalogues the six (source, SHA-256, terms as Q2310 records them; cited and
paraphrased); `.gitignore` names `doc/rfc2315.txt`. RFC 2315 is paraphrased in source, not quoted.

**Teaching.** The running example now meets 149 and settles over 157 with eleven not checked (the row moved out of
*not checked*); `how-a-document-becomes-pdfa.md` stages 2 and 5 and *Run it* corrected from a run, stages 2 and 5 re-read
whole and stamped.

**Ledger.** PDF/A row `signature-object-conforms-to-pkcs7`: `Unchecked` → `Implemented`. No ISO 32000 clause row
touched. No owner audit file edited; `expected-failures-current.json` unchanged (empty).

**Gates.** `final.sh` over `pdf-archive`, `pdf-archive-convert` and their seventeen reverse dependencies, one run, stamps equal: fmt 0, clippy 0, bins 0, windows 0, nextest 100, doc 0, conformance 100, fuzz 0, the validator's corpus 0, the converter's corpus 0, `pdf-model` corpus 0, `raster_golden` 0, `drawn_while_read` 0. Nextest's two failures (4964 of 4966 passed), neither in the manifest: `the_kio_worker`, whose inner build waited on the package cache lock, and a `viewer-gtk` test whose GTK found no display; rerun alone under `xvfb-run -a`, both pass (0). Conformance failed only on this paragraph's placeholder; rerun on this record: 0.

**Left, in order.** (1) A bare CFF's `/Differences` `.notdef` held to glyph 0's width (`pdf-font`). (2) The XMP
serialisation on Adobe's Part 1, argued clause by clause first. (3) The ICC texts catalogued into the tag lists.
(4) The font validators, Type 1 and CFF now that their texts are held (ADR 6439's order).
