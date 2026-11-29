# 2351 — Every lookup-table shape is evaluated, lut16 Lab is legacy, grey under Lab is lightness, an intent falls back to perceptual

A fix round in the worktree `pdf-viewer-lane3`, over review 2344 (I01 to I05, and I08's illuminant).
Each finding's test, on a profile built byte by byte in `crates/pdf-colour/src/icc/stage_tests.rs`,
was written first and seen to fail on the unfixed source (ten of ten); I08's was written with its fix.

- **I01, I02.** `parse_mab` and `parse_mba` are one `parse_v4_table`; `Lut` gains the M curves and
  matrix a `mAB ` tag runs after its table, and a table with no CLUT passes its inputs through. All
  four combinations of ICC.1:2022 clauses 10.12.1 and 10.13.1 are evaluated; a tag whose counts no
  arithmetic joins is refused (ADR 3973). The self-contradicting comment is gone.
- **I03.** `lut16Type` reads legacy PCSLAB whatever the version (clause 10.10); the header's version
  decides no encoding, so `Profile::version_4` and its plumbing are removed (ADR 3974). The fixture
  comment that stated the misreading is corrected.
- **I04.** A grey curve under PCSLAB is L\*/100 (Annex F.2; ADR 3976).
- **I05.** A missing intent's table falls back in clause 8.10.2's order, A2B0/B2A0 before the
  colorimetric table, in both directions (ADR 3975).
- **I08, the illuminant.** A version 5 profile whose PCS illuminant is not D50 is not read, which is
  §8.6.5.5's substitution of the alternate for a later version this reader cannot process.

Ledger: no status changed (8.6.5.5 and 8.6.5.8 stay `implemented`); their test lists gained the new
tests.

**Gates.** fmt 0; clippy `-D warnings --all-targets` over `-p pdf-colour -p pdf-model -p render-cpu
-p conformance` 0; nextest `--lib --bins --tests` of the same set 0 (4232 passed, the manifest's 0
expected); rustdoc `-D warnings --document-private-items` of pdf-colour 0; `cargo test -p conformance`
0 after this record. No public type changed, so no fuzz check is owed. Launch 101 at both of two
readings: 37 figures banded, 1 outside, `PDF20_AN001-BPC.pdf`'s `peak_anon_mib` 6.711 and 6.625
against 4.0 to 6.5 (rounds 2348 to 2350 read 6.0 to 6.3). The document's two profiles are a version
2 matrix and a version 2 PCSXYZ grey and it names no intent, so no line this round changed runs for
it, and nothing changed allocates by the hundred kilobytes; the miss is held open until a reading
of the base clears it. Turn not run: no corpus page's colour path was shown to change.

Left, in order: I06 (table shape against the header and `/N`), I07 (required TRCs read as linear),
I08's device classes — each needs a repair class on ADR 3477's channel declared by `pdf-colour`
and mapped by `pdf-archive`; then I09 to I11.
