# 2661 — A filled field's font drawn from a machine's face is given that face, fitted where its licence allows

2026-12-09, `pdf-viewer-lane6` on branch `round-2658` (d66bae660).

- **The construction (ADR 5493, A2116's option 3)**: `for_an_unembedded_font` takes the face the
  window drew by its bytes (`shipped_program::drawn`); a machine's face goes in unmodified at its
  own widths and no scale, and otherwise through `fitted::machine_face`, the shipped faces' order
  (scale, restate, rename, measure) with `modified_name::own` as the rename: every identity record
  of the `name` table states `QuorraText`, style and legal records kept, and an OpenType face's
  `CFF ` Name INDEX, `FullName` and `FamilyName` written over at their own lengths: no record says
  which names a machine face's licence reserves. Table 124 decides the key. **The licence
  refusal**: a restricted or bitmap-only `fsType` (ADR 2773) is `EmbeddingForbidden`, named by the
  save as `Unshown::FieldFontEmbeddingForbidden`.
- **The test that failed first**: pdf-model's `tests/machine_face_fitted.rs`, its own binary,
  turns the machine's fonts off and hands the window the repository's synthetic fixtures through
  `pdf_font::provider`: the `glyf` and OpenType `CFF ` fixtures at widths 400 against 500 failed on
  the tree without the change (claim `Removed`, `FieldFontNotEmbedded`) and keep it after, each
  copy naming no face, each typed glyph's program advance within 1/1000 of the width and its
  outline the window's; the `glyf` fixture at `fsType` 0x0002 removes it as
  `FieldFontEmbeddingForbidden`. ADR 4989's test drew its Times from any machine face with a
  Cyrillic A; it now stands on the shipped face alone (code 97 naming `A` beside 65, `/ToUnicode`
  making it `a`, at two widths), a refusal on every machine.
- **veraPDF 1.30.3 UA-1** on `PDFUA-Ref-2-10_Form`, `/DR` font restated as `DejaVuSans` and
  `NimbusSans-Regular` at widths 400, `example.text.text` filled "Jane Doe" (`r2661/vera/`): Nimbus
  Sans (`CFF `, `fsType` 0x0004) drawn at 0.72; claim kept, `/FontFile3 /OpenType`, compliant, 106
  rules, none failed; `qpdf --check` clean. No `glyf` face leads a family here: the fixture test.
- **`pdf-signature`'s on-disk test** (record 2618's left): `tempfile::Builder`'s directory, dropped
  (`ScratchDir` by `#[path]` cannot reach a unit test there: `src/signature/tests/` does not exist).

**Trap.** A test of a refusal that leans on a glyph "no face has" leans on the machine: the
window widens to any installed face that has it. Refuse through what the program cannot state.

**Left, in order.** (1) The archive's restatement of a machine's face (`fonts.rs`, ADR 2773)
renames Liberation alone; `modified_name::own` is the reading for it. (2) Record 2598's left.

**Gates.** Over pdf-font, pdf-model and pdf-signature: fmt 0, clippy `-D warnings --all-targets` 0
(after two lint fixes), their Windows lint 0 (`platform-check --lint` 101 on main's `viewer-confined`
`relay.rs:95`, another lane's); the bins 0; nextest `--lib --bins --tests -j 8` under `xvfb-run -a` with
pdf-transform, quorra-draw, pdf-archive and viewer-core 7 518 of 7 518, the manifest expecting none;
rustdoc private 0 for all three; fuzz check 0; conformance 0 after `git add -N`, its record findings fixed.
