# Review 2499 — the signature parsers, audited for what a hostile signature can make them do

2026-12-03. A read-only audit of the DER and ASN.1 readers in `pdf-pki` and `pdf-signature`, of the
`/DSS` and VRI readers, of the path search, and of the XML reader that trusted lists, signature
policies and SAML assertions share. It also asks where the viewer process runs them. It audits main
at `e15592696`, and was worked in the worktree `pdf-viewer-audit`. Nothing was built or run. Each
finding is evidence from reading the code, and each names the failing test a fix round writes first.

Findings:
[`2499-signature-parsers-hostile-signature-audit/findings.json`](2499-signature-parsers-hostile-signature-audit/findings.json),
`2499-G01` to `G10`: 5 high, 2 medium, 3 low. Each one is filed under one of review 2498's shapes,
and its fix group is one of 2498's.

## The question

CLAUDE.md principle 3 asks for explicit memory and time budgets against pathological content. A
signature is the part of a document that brings its own certificates, its own revocation material,
and even its own policy document. This review reads those readers as a hostile signature,
certificate, CRL, OCSP response or trusted list would. It asks:

- is every DER length checked against what remains, and is nesting bounded?
- are SET OF and SEQUENCE OF counts bounded before per-entry work?
- is the path search bounded in candidates and depth, with cycles detected?
- are key sizes bounded?
- is the XML reader bounded in depth, entities and size?
- which of these run in the viewer's own process, and when?

**Where they run.** A Sonnet census traced every `pdf_signature` caller. The full verification runs
in `viewer-core`'s `Open::about`, on the thread that owns the `Viewer`. It runs at the first
`Report` a host sends after page one is presented, and again for a PAdES signature at
`viewer.rs:834`. `quorra`, `viewer-host`, `viewer-ffi` and the GTK host run `viewer-core` in
process, so that is the unconfined process (2307-S01). No caller passes a deadline or allowance
into `pdf-signature`. The trusted-list refresh runs on the host's own `fetch-trusted-lists` thread,
when a person asks for it.

## What was read

Read at the lines named:

- `pdf-pki/src/der.rs`: 15-72 (bounds), 140-206 (`Value`, `children`), 268-362 (`next_value`),
  499-560 (`definite_throughout`, `canonical_throughout`, `precedes`), 763-818
  (`end_of_contents`). `x509.rs`: 633-650.
- `pdf-signature/src/trust.rs`: 88-108, 961-1237 (the search, `extend`, `crl_signers`) and
  1245-1285 (`walk`'s opening).
- `revocation.rs`: 529-560 (`certificate_list`), 660-730 (`entry_named`), 1378-1434 (`read`,
  `absorb`), 1806-1912 (`answer`), 2030-2165 (`from_list`), 2278-2300 (`from_response`), and the
  loop heads of `authorised`.
- `signature.rs`: 1690-1720 (`chain_trust`), 2456-2504 (`with_stored`, `cms_trust_beside`).
  `signature/security_store.rs`: 120-265.
- `xml.rs`: whole, to line 235. `trusted_list.rs`: 251-257. `xml_signature.rs`: 160-186 and
  240-250. `saml.rs`: 225-282. `policy_rules.rs`: 1627-1690 and 1750-1762.
  `policy_rules/ts_119_172_2.rs`: 270-292.
- `viewer-core/src/notes.rs`: 912-990, 3170-3185, 3236-3250 and 3322-3335.
  `viewer-core/src/command.rs`: 1025-1055.
- `pdf-syntax/src/document/cache.rs`: 100-175. `document.rs`: 84. `parser.rs`: 80.

**Two Sonnet censuses.** The first covered every loop over ASN.1 values in both crates (about 140)
with its bound, every allocation sized from decoded bytes, and every recursion. The second covered
every caller of `pdf_signature` and its trigger. Their leads were re-read before filing.

**Not read:** the signature arithmetic past its size bounds (`bigint`, `pkcs1`, `pss`, `dsa`,
`ecdsa`, `ed448`, `eddsa`), `canonical_xml.rs` past its module comment, `revision.rs`, the
timestamp chain, `ts_119_172_3.rs`, and the trusted list's determination and qualifications.

## What holds

- **The DER reader.** Each length is read from at most four octets and checked against what
  remains before it is used (der.rs:325-348). A reader is refused past 2 MiB (:274). Indefinite
  lengths are accepted where RFC 5652 writes BER, and `every_length_is_definite` refuses them where
  it writes DER. That is a stated choice (ADR 0215), so this review does not file it. Every
  recursion is bounded by `MAX_DEPTH` = 16. The indefinite-length scan costs depth x input. The
  canonical check, including SET OF order, is linear at each level. Nothing in the reader
  allocates.
- **Counts.** Extensions (64), CRL entries (100 000, refused and not cut), single responses (256),
  responder certificates (16), CMS certificates (64), attributes (64), archived material (256),
  name-constraint subtrees, names and RDNs, and policy nodes (1 024) are each bounded before
  per-entry work. The census found 15 loops with no count of their own. Each of them is linear in a
  2 MiB input, and none does quadratic or cryptographic work per entry, so none is filed.
- **Key sizes.** RSA and DSA moduli are capped at 8 192 bits, RSA exponents at 256 bits and the DSA
  subgroup at 512 bits. The curves are fixed.
- **The XML reader.** It refuses a document type declaration, so no entity is ever defined. Only
  the five predefined entities and character references are expanded. Depth is capped at 16, and
  every input has a byte bound (trusted list 32 MiB, policy 256 KiB, SAML 64 KiB).
- **The path search.** It detects cycles: a certificate already in the path is skipped
  (trust.rs:1144). `Material::read` already removes duplicate items by their bytes (2313-S03's first
  half).

## The findings, by what a hostile signature buys

**A hang from 13 KB (G01).** The step bound is charged only when an anchor's name matches, so a
search that never reaches an anchor is bounded by depth and width alone. That is 64^7 nodes. It is
2498's R01 shape in certificate form: a walk bounded by depth and by nothing else. It runs at least
four times per signature, in the host, after page one, with no stop. It also corrects 2313-S05's
premise that the search is bounded per call.

**The store, one value per reference (G02, G03).** `/DSS` and VRI streams are decoded once per
reference. The decode cache is 4 MiB, so a cyclic pattern misses on every reference. Each decode is
held, and each is allowed up to the document's 1 GiB, although the DER reader will use 2 MiB of it.

**Quadratic dedupe per validation (G04, G05).** Stored certificates are re-parsed and compared
pairwise by their bytes for every path validation. Revocation material is merged with `contains`.
Both run several times per signature, for up to 1 024 signatures.

**XML that copies one value per element (G06, G07, G08).** One namespace URI is copied twice into
every element. Because a signature can store its own policy document, this one is reached from the
document itself: 256 KiB of policy becomes about 1.8 GiB. A trusted list asks for terabytes.
Resolving a prefix is a linear scan of the bindings, and ordinary attributes are not charged to the
budget.

**Cuts and misreads (G09, G10).** The high-tag-number form is misframed instead of refused. The
candidate cut at 64 is silent and is reported as "no path".

## Fix groups, in order

1. **F1-the-walk-and-the-cut**: G01 first, because it is the cheapest hang. Charge a step per node
   and memoise the issuer names that lead nowhere. Then G10, on 2498's C5 `Cut`.
2. **F5-memo-and-index**: G04 (parse the store's certificates once per document and remove
   duplicates through a set), G02 (one decode per stream object in the store), G05 and G07.
3. **F2-shared-values**: G06. Intern the namespace URIs in the `Tree`, and charge their bytes.
4. **F3-charge-where-made-and-read-under-length**: G03 on C7's `decoded_up_to` at
   `der::MAX_VALUE`, with a total for the store. Then G08.
5. **F0-instrument-and-crashes**: G09. The tests of every group above are built on C8's harness;
   the new suites are `tests/hostile_paths.rs`, `tests/hostile_store.rs` and `tests/hostile_xml.rs`.

## Not re-filed

- **2313-S03**: the second half of this finding is still open. A total budget on revocation
  material is still missing: 1 024 distinct lists, each verified and searched per subject. G05 is
  the merge, not the search.
- **2313-S04**: the unbounded `ds:Reference` count in a trusted list's signature.
- **2313-S05**: verifications across calls. G01 is the bound missing within one call.
- **2319 G01 to G13** and **2468 S01 to S10**: semantic findings. None of them is about a bound.
- **2366-Z03**: no fuzz target opens a `Document` and calls into `pdf-signature`. Every test above
  is also a seed for that target.
- **2307-S01**: the default windows are unconfined. Every "in the host" above depends on it.
- **2498-R12 and Q1743**: whether a host-side read may stop itself under an allowance. G01's
  bound is a work bound of that kind.

## Questions

None. Q1743 already asks the one question these fixes depend on.
