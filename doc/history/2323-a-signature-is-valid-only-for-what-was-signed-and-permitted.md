# 2323 — A signature is called valid only for what was signed and permitted, and the latest revocation answer decides

Round 2323 fixed review 2319's groups F1 and F2 and review 2313's S03, in `pdf-signature` and
`viewer-core`. ADRs 3937 (the word binds the range and the later changes), 3938 (Table 257's lists
are closed; what places a signature is signing) and 3939 (the latest revocation answer; a hold;
a scoped list; one copy of each item).

- **G01, G02, G03.** `verdict::Binding`, made only by `Binding::of_range`, is a required input of
  `Verdict::of`/`reached` and of `level::determine`'s re-run: a range that leaves out more than
  the value or stops inside its revision is `RangeLeavesBytesUnsigned`; a later change the
  `/DocMDP`, `/UR3` or `FieldMDP` transform does not permit, could not rank or was never compared
  against is `ChangedAfterSigning`. `notes::Compared` takes the comparison once per signature;
  `field_mdp_of` gives the FieldMDP comparison its caller and `ranked_by_field_mdp` its sentence.
- **G05.** `Kind::Unclassified` is not permitted at `/P` 2 and 3; `drawn_with` and
  `extend_containers` keep a second signature's appearance resources, `/Annots`, `/Fields` and
  `/SigFlags` inside signing, so a second signature on a level 2 document is still permitted.
- **G04, G07, G08, S03.** `revocation::decide`/`latest`; `Undetermined::OnHold` (withholds the
  word whatever the host accepts); `Undetermined::ScopedByDistributionPoint`; `Material::read` and
  `absorb` deduplicate by bytes.
- **Failing first.** `crates/viewer-core/tests/signature_binding.rs` was run against main's
  sources: the G01 and G02 tests failed there and the control passed. The pdf-signature tests use
  the new types and were not run on main; each states the case main answered otherwise.
- The teaching walk follows the code (2312-A07, 2321-W04, W06, and the stages these touch).

Left: a fill writing `/NeedAppearances` or `/DR` fonts is now said as not permitted; a
per-document budget for distinct revocation lists; a hold after a proven best signature time
(clause 5.5.4); the census example ranks no later update.

**Gates.** fmt --check 0; clippy -D warnings --all-targets over pdf-signature, pdf-pki, pdf-model,
viewer-core and conformance 0; pdf-sandbox bins 0; nextest --lib --bins --tests of those five
under xvfb-run 0 (5 135 passed, none failing, so expected-failures-current.json is unchanged and
empty); rustdoc -D warnings --document-private-items of pdf-signature and viewer-core 0; fuzz
`cargo check --bins` 0; `cargo test -p conformance` 0 once this paragraph was written. Launch,
alternated with the base: `PDF20_AN001-BPC.pdf` peak_anon_mib base 5.8, 4.8, 5.9, this tree 6.648,
7.094, 5.9, 6.508 (band 4.0 to 6.5). The gate takes that figure from one child (`launch_path.rs`,
"One, because the figure has no clock in it"). Eighteen alternating first-page children of the two
launch binaries read peak less mapped 19 158 and 19 194 KiB (medians; each 18.5 to 20.0 MiB),
heap 11 812 and 11 884 KiB, 13 threads each, and the same 416 KiB of the binary's own anonymous
pages. So the two do not differ; the gate's single child spreads over 1.4 MiB.
