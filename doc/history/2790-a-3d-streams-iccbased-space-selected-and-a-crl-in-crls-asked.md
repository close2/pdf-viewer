# 2790 — A 3D stream's ICCBased space selected, and a CRL in `crls` put to the owner

2026-12-11, `pdf-viewer-lane5`, `round-2790`, the validator lane. One reading, one question; ADR 6525, Q2291.

- **A 3D stream's `ICCBased` space is a selection on its annotation's page** (ADR 6525). The brief's premise
  only half held. Section 6.2.4.2's profile rows read every `ICCBased` array the file states, so they already
  judged a 3D stream's profile, at both parts; a new test pins it. The selection rows did not: Annex B.2.3 has
  the artwork specified in the space its entry names, and `Walk::three_d_artwork` now records an `ICCBased` one
  there beside the page's output intent and the page group's blending profile, whatever its family, so part
  4's duplicated-profile row judges it. A `CalRGB` array is device-independent and no row restricts it: nothing
  is recorded, and a test pins that it wants no licence where `DeviceRGB` does. No part 2 row reads selections.
- **The converter**: the duplicate collapse writes the artwork's array `DeviceCMYK`, as it writes a page's.
  Table 311 admits neither value, so the file breaks that table before and after alike, and the artwork is not
  drawn here. `tests/archive_three_d_artwork.rs` holds that answer, and the `DefaultRGB` route for a page whose
  only RGB use is the artwork, beside a CMYK intent. veraPDF 1.30.3 at 4e fails both sources (6.2.4.3-2 and
  6.2.4.2-3, each beside 6.7.3-3) and passes both outputs.
- **Annex B.1 and a CRL in `crls`**: not settled by the text. The annex builds on 12.8.3.3.1's signed attribute;
  RFC 2315 section 9.1, which it names, gives the signed-data object a `crls` member outside every attribute,
  which the annex never names (RFCs 2315 and 5652 were read from the IETF's copies; the tree holds neither).
  Q2291 asks; `signatures/revocation-information-held-in-the-crls-member` is `Unchecked` with its reason naming
  it, and `coverage.rs` names the row beside the attribute row.
- A census of 3 413 files with object streams expanded (calibrated on a planted array) found 18 3D streams.
  Three name a space, all 4e: `CalRGB` in `6-2-4-1-t01-pass-a`, an RGB `ICCBased` in `-pass-b`, `DeviceRGB` in
  `6-2-4-3-t02-fail-a`. qpdf could not read 32 files under `doc/corpora`. No verdict moves; no ruling moved.
- Four new unit tests and two converter tests; with the recording neutered the duplicate-row test and the
  selection assertion fail and the profile-row pin passes. Stage 2 of `how-a-document-becomes-pdfa.md`, which
  the teaching gate named, re-read whole: unchanged, stamped. No ledger row moved; no owner audit file edited.

**Gates.** `final.sh`: the template's stages over `pdf-archive` and `pdf-archive-convert`, plus `gates_bins` and the
brief's two corpus gates; no fuzz check (no public type or signature changes) and no pdf-model gate (pdf-model does
not depend on `pdf-archive`). Before it, `cargo test -p pdf-archive editions` 7/7. Stamps equal: fmt, bins, docs,
`gates_bins` 0; clippy and the Windows lint 101 (the new test file lacked the suite's `expect` of `clippy::panic`);
nextest 1672 of 1672; conformance 539 of 540 (the teaching stage); the corpus 0 (no `missed`, `over` or unreached
ruling); `archive_corpus` 0, 8 of 8. On the final source, the same script less `gates_bins` and the corpus stages,
which neither the attribute nor the stamp reaches: stamps equal, every stage 0; nextest 1672 of 1672, failed 0 and
expected 0 against `expected-failures-current.json`; conformance 540 of 540.

**Left, in order.** (1) The owner's answer to Q2291, and the row it decides. (2) Lane 4's `draws_in_rgb` counts the
3D use at part 2 too. (3) A refusal by name for a 3D stream's array in `duplicate_profiles`, if Table 311 is to be
judged. (4) The PAdES rows need ISO 14533-3. (5) RFC 3161 section 2.4.1 and RFC 5816, once held.
