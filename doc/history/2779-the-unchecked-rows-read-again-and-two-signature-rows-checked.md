# 2779 — The unchecked rows read again, and two signature rows checked

2026-12-11, `pdf-viewer-lane5`, `round-2779` (9eb8458a7), the validator lane. 23 rows were `Unchecked` (the brief's 25 counted two comments).

| row | re-read against its clause and the tree | what a check needs |
|---|---|---|
| `logical-structure/tagged-pdf` | true | nothing: a clause family, carried by its rows |
| `logical-structure/word-boundaries` | true; a history phrase dropped | a script per run and word segmentation, neither stated |
| `conformance/no-deprecated-features` | stale: its counts were Arlington's `latest`, `pdf_spec` compiles `2.0`; dropped | a dictionary-to-type resolver, and a feature reading |
| `fonts/font-programs-conform-to-their-own-specifications` | true; now cites ADR 6439 | sfnt, CFF and Type 1 validators, and their texts held (ADR 6439) |
| `fonts/font-programs-embeddable-without-permission` | true | a licence, not a file fact |
| `graphics/destination-profile-conforms-to-an-icc-edition`, `graphics/icc-profiles-conform-to-a-permitted-edition` | true | ICC.1:2003-09, ISO 15076-1's clause 7 |
| `graphics/colour-is-specified-device-independently` | true | nothing: the 6.2.4.3–6.2.4.5 rows carry it |
| `graphics/icc-profiles-conform-to-the-version-they-name` | stale: `spac` is judged on the common tags, and `scnr` under ICC.1:2022 is untranscribed too | the unheld versions' texts; those classes' forms |
| `graphics/jpeg2000-device-colour-the-image-dictionary-states`, `…-the-codestream-defines` | true | nothing: delegated; no soft-mask descent |
| `annotations/appearance-graphics-conform` | true | nothing: delegated; a shading's function unwalked |
| `forms/removed-scripts-kept-as-xfdf` | true | nothing: it binds a processor |
| `signatures/signatures-use-signature-fields` | now checkable: **checked** | — |
| `signatures/pades-profile`, `signatures/timestamped-signature-meets-a-pades-t-profile` | true | ISO 14533-3 |
| `signatures/timestamped-file-follows-the-base-standard` | true, and the cheapest left | a §12.8.5 predicate; `pdf_signature` has the readers |
| `signatures/signature-object-conforms-to-pkcs7` | true | RFC 2315, and an argument for RFC 5652's object |
| `signatures/revocation-information-is-a-signed-attribute` | stale: ISO 32000-1 12.8.3.3.2 prints the identifier; **checked** | — |
| `metadata/xmp-packets-describe-one-resource` | true | ISO 16684-1 section 7.4; `rdf:about` kept |
| `metadata/xmp-packets-meet-the-xmp-serialisation` | true; "five rows" was four | ISO 16684-1 7.4–7.9; part 2's W3C RDF/XML grammar |
| `metadata/schema-associated-file` | true | ISO 16684-2 |
| `metadata/identification-amendment-and-corrigendum` | true | nothing a file states |

- **Checked.** `signatures-use-signature-fields` (ADR 6437): a `/Perms` entry or typed `Sig` object no `FT Sig` field
  holds, `UR3` included by section 5.1's "as modified". `revocation-information-is-a-signed-attribute` (ADR 6438): ISO
  32000-1's attribute unsigned. No corpus file exercises either (a census of 2 910 with object streams expanded named only
  a plant); three of four new unit tests fail with the predicates neutered. The converter answers both as the B.1 rows.
  Three history phrases dropped, a stale corpus claim struck; no ledger row moved; no owner audit file edited.

**Gates.** `final.sh`, stamps equal: fmt, bins, rustdoc and `gates_bins` 0; `pdf-archive`'s corpus 0 (`missed` and `over` 0 in all six parts);
`archive_corpus` 0 (8 of 8); clippy and the Windows lint 101 (`similar_names` in a test helper); nextest 1658 of 1659 (`editions`: three new
ISO 32000-2 numbers had no `SHIFTS` row); conformance 100 (this paragraph, and Stage 2 of `how-a-document-becomes-pdfa.md`, re-read whole and stamped:
the invoice now meets 149 over 157, eleven unchecked). On the final source, the same script less its corpus stages, which no later hunk reaches, stamps
equal: fmt, clippy, bins, the Windows lint and rustdoc 0; nextest 1659 of 1659, failed 0 and expected 0 against `expected-failures-current.json`; conformance 539 of 539.

**Left, in order.** (1) `signatures/timestamped-file-follows-the-base-standard`. (2) B.1 and a CRL in `crls`. (3) `doc/pdfa-remedies.md`.
