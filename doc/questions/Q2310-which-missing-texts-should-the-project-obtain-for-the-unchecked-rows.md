# Q2310 — Which missing texts should the project obtain for the unchecked rows?

Source: round 2809; round 2805's table of the unchecked rows (`doc/history/2805-*`); ADR 6439 (what a font-format
validator takes); A51, A60 and A169 (the owner's past answers on buying a text).
Status: **open** — answered when `A2310-which-missing-texts-should-the-project-obtain-for-the-unchecked-rows.md` exists beside this file.

## What was found

Parts 2 and 4 now carry 21 `Unchecked` rows (A2291 withdrew one; ADR 6677). Eleven wait on something no text supplies —
a licence, a fact the file does not state, a delegation, a language condition, a processor's duty, or (for
`conformance/no-deprecated-features`) a resolver this tree lacks.
The other ten wait on a text this tree does not hold. Each publisher's page was read on 2026-12-11; "free" below
means the publisher offers the text without charge, and every text is held as `doc/third-party-data.md` holds the
rest: a local file under the ignored `doc/` or `doc/md/`, cited and paraphrased, never redistributed.

| text | free? where, and what its terms permit | rows it unblocks | what judging them then takes |
|---|---|---|---|
| **RFC 2315**, PKCS #7 v1.5 | free: `https://www.rfc-editor.org/rfc/rfc2315`; the Internet Society's 1998 notice permits copying unmodified with the notice | `signatures/signature-object-conforms-to-pkcs7` | an argued comparison of RFC 2315's `SignedData` with the RFC 5652 one `pdf_signature::cms` reads, then a check of what the older object forbids (versions, choices it lacks); one round |
| **Adobe Type 1 Font Format** (v1.1, 1993) and **Technical Note #5015** (Type 1 supplement) | free: `https://adobe-type-tools.github.io/font-tech-notes/` (`pdfs/T1_SPEC.pdf`, `pdfs/5015.Type1_Supp.pdf`); the page states CC BY-ND 4.0, whose grant covers keeping and sharing an unmodified copy; whether it covers the documents' own text and not only the repository is not stated | `fonts/font-programs-conform-to-their-own-specifications` (its Type 1 third) | ADR 6439's third validator: the clear-text dictionary, eexec, every charstring interpreted; a round or more |
| **Technical Notes #5176** (CFF) and **#5177** (Type 2 charstrings) | free, same page (`pdfs/5176.CFF.pdf`, `pdfs/5177.Type2.pdf`), same terms | the same row's CFF third; also the reading ADR 6678 leaves, a bare CFF's unencoded code | ADR 6439's second validator; the bare-CFF reading is a small round of its own |
| **ISO/IEC 14496-22**, Open Font Format | **not confirmed free.** ISO's old free list (ITTF) is closed and says its deliverables are now free on the ISO and IEC webstores, and the webstore refused automated reading; a search result shows the current edition priced at CHF 227. Microsoft's OpenType 1.9.1, read online and not kept, is the stand-in ADR 6439 names | the same row's sfnt third, beside Apple's TrueType Reference Manual (free online) | ADR 6439's first validator, instruction streams the hard part; a round or more |
| **ICC.1:2010-12** (technically identical to ISO 15076-1:2010, per `https://www.color.org/v4spec.xalter`) and **ICC.1:2003-09** | **free on request, fee not stated**: the same page says copies of past specifications are available on request, through `https://www.color.org/request_past_icc_specs/`, a form asking a name, an e-mail and a reason; the ICC says past versions should not be used for new implementations. No licence grant is printed in the ICC's texts; ICC.1:2022 is already held on the same unstated terms | `graphics/icc-profiles-conform-to-a-permitted-edition` (part 2's third and fourth texts), `graphics/icc-profiles-conform-to-the-version-they-name` (profile versions 4.1 to 4.3), `graphics/destination-profile-conforms-to-an-icc-edition` | the tag lists are judged already; the rest is a profile validator — every tag type's structure — which is large. Profile version 2.1.0, the commonest, still names a text neither request returns |
| **Adobe XMP Specification Part 1** (April 2012) | free: `https://www.adobe.com/devnet/xmp.html`, file at `https://github.com/adobe/XMP-Toolkit-SDK/blob/main/docs/XMPSpecificationPart1.pdf`; Adobe says it is "also covered" by ISO 16684-1:2012 but not that the two are identical; its terms beyond a patent licence were not read | `metadata/xmp-packets-meet-the-xmp-serialisation`, and half of `metadata/xmp-packets-describe-one-resource` (the reader must also keep `rdf:about`) | first, the owner's word on whether it may stand for ISO 16684-1 sections 7.4 to 7.9, argued by comparing it with the preview's sections 1 to 7.2; then the serialisation rules; a round |
| **ISO 16684-1:2012**, whole | paid (the held copy is a preview to section 7.2) | the same two rows, with no stand-in | as above |
| **ISO 16684-2:2014** (reconfirmed 2025) | paid, about CHF 180 (`https://www.iso.org/standard/57422.html`); no free equivalent found | `metadata/schema-associated-file` | validating an XMP schema description against its RELAX NG; a round |
| **ISO 14533-3** | paid, CHF 135 for the 2025 second edition (`https://www.iso.org/standard/88298.html`); part 4 names the 2017 edition, which ISO has withdrawn and supplies through customer service | `signatures/pades-profile`, `signatures/timestamped-signature-meets-a-pades-t-profile` | the profile checks against the edition part 4 cites. Part 4's section 6.5.2 NOTE 1 calls a signature meeting both §12.8.3.4 and the 2017 edition's 6.4.2 equivalent to EN 319 142-1's B-B level; ETSI's ENs are generally free, but this one's page was not read, it is not held, and a NOTE is informative, so its standing in for the basic profile is the owner's word, not this file's |

Prices are search results from iso.org's own pages, which refused automated reading, and are not authoritative.

## Why it needs the owner

Obtaining a text is the owner's act and the owner's money. A51 declined ISO/IEC 15444-2 until a gap-free claim is
wanted, and the free identical ITU text was then fetched at the owner's request (A169). A60 declined ISO 19005-3. A
free text still needs the owner to fetch it (two of them behind a request form that asks for a name and an e-mail),
and a stand-in text needs the owner's word that it may stand.

## The question

1. **Which of the free texts should be fetched?** Suggested: all of them — RFC 2315, the four Adobe font texts, and
   ICC.1:2010-12 and ICC.1:2003-09 by request.
2. **May the free stand-ins stand?** Adobe's XMP Part 1 for ISO 16684-1 sections 7.4 to 7.9, and OpenType 1.9.1 for
   ISO/IEC 14496-22, each only after a round argues the identity of the clauses it uses. Suggested: yes, on that
   condition.
   The same for EN 319 142-1 standing in for ISO 14533-3:2017's basic profile, on part 4's NOTE 1.
3. **Should any paid text be bought?** ISO 14533-3 (two rows), ISO 16684-2 (one row), ISO 16684-1 whole (only if 2
   is no). Suggested: not now, as A51 answered; asked again when a gap-free claim is wanted.

**Suggested order of the work** once texts arrive: RFC 2315 (one text, one row, one round); the bare-CFF reading
on #5176; the XMP serialisation on the stand-in, if allowed; the ICC texts, catalogued with the tag lists extended to
them; then the font validators one format at a time, as ADR 6439 orders them, by the corpus's count.
