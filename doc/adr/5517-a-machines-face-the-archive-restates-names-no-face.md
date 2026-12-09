# 5517 — A machine's face the archive restates names no face

Session 2664. Status: **accepted**, built in `pdf-font` (`modified_name::own_as`, `own_subset`) and
`pdf-transform` (`archive/fonts.rs`'s `renamed_modified_face`, `archive/fonts/machine_cid.rs`'s
`renamed`). ADRs 2773, 2807, 2828, 2838, 5493; `doc/questions/A550`; ISO 32000-2 §9.6.3, §9.9.2
and Table 117; ISO 19005-2 sections 6.2.11.4.1 and 6.2.11.5; ISO/IEC 14496-22's `name` and `OS/2`
tables; Adobe Technical Note #5176.

## Context

ADR 2773 has an archival conversion embed the face of this machine's the window drew a font from,
where its `OS/2` `fsType` admits embedding, and restate its advances to the file's widths where
they differ (ISO 19005-2 section 6.2.11.5), or write the window's fitting into its outlines. Each
of those writes a modified copy of the face. The copy went through `renamed_modified`, which is
A550's reading for Liberation: it takes out "Liberation" and nothing else. A Nimbus face restated
that way kept "Nimbus Sans" in every identity record and in its `CFF ` table's names, and a face
whose licence reserves other names kept those. ADR 5493 settled the reading for the field writer:
no record says which names a machine face's licence reserves, so a modified copy keeps none.

The composite route (ADR 2807, ADR 2828) restates a machine face's subset too, and renamed nothing.

## Decision

1. **A modified copy of a machine's face is renamed by ADR 5493's construction**, on every route
   the archive writes one: the simple font's restated or fitted face (`renamed_modified_face`,
   asked by the face's authority) and the composite font's subset whose advances were restated
   (`machine_cid::renamed`). Every identity record of the `name` table and, in a `CFF ` program,
   the Name INDEX, `FullName`, `FamilyName` and — new here — each Font DICT's `FontName` (a
   CID-keyed font names its parts there) state `QuorraText`; style, copyright and licence records
   stay. A shipped, pack or operator face keeps A550's reading.
2. **A machine's face at its own advances and unscaled goes in unmodified, under its own names**
   (ADR 5493's third point). A §9.9.2 subset alone is the embedding the clause describes, and keeps
   the face's names: the program is cut, not changed.
3. **§9.9.2's tag stays in front.** It names the subset and not the face, so a renamed identity
   that began with six uppercase letters and a plus sign keeps them, and the archive's one record
   of subset names can still retag it (ADR 2838).
4. **The dictionaries state the renamed copy's name.** Table 117 makes a Type 0 `CIDFont`'s
   `/BaseFont` "the value of the CIDFontName entry in the CIDFont program", so a renamed bare
   compact subset is named by its renamed Name INDEX entry — the tag and `QuorraText` repeated to
   the entry's length, since the rename moves no offset. A Type 2 `CIDFont`'s is §9.6.3's
   derivation, the tag and the program's PostScript name: `TAG+QuorraText`. A simple font's
   `/BaseFont` is the producer's statement and is not touched, as for every renamed shipped face.
5. **The licence refusal is the loss `machine-face`**, which the archive's vocabulary already has
   (ADR 2773): a face whose `fsType` forbids embedding is never embedded, the shipped face goes in
   and the loss is named, and a profile withholding it stops. No new entry is needed, because the
   statement says what the reader loses — the face the window drew — and that is the same loss
   whatever kept it out.
6. **A copy whose names cannot be rewritten is not written**: `Because::NotBuiltYet` with its own
   sentence, `MACHINE_FACE_NOT_RENAMED`.

## Costs

- The rename appends its strings to the `name` table's storage and leaves the old ones there,
  unreferenced, so that a legal record sharing their bytes keeps them (`modified_name`'s rule). No
  record points at them and no reader reads them; a byte search of the program still finds them.
- The bare compact subset's name is `QuorraText` cut or repeated to the face's name's length.

## Witnesses

`crates/pdf-transform/tests/archive_machine_face_renamed.rs`, its own binary because it turns the
machine's fonts off and hands the window the repository's synthetic fixtures through
`pdf_font::provider`: the `glyf` and OpenType `CFF ` fixtures at widths 400 against 500, converted
to PDF/A-2b with nothing authorised, embed the machine's face with every identity record
`QuorraText` and the `CFF ` table naming no face; the two failed without the change. The `glyf`
fixture at its own widths goes in byte for byte. Restated to `fsType` 0x0002 it is refused, the
decision `Unauthorised` with the loss `machine-face`, and with that loss authorised the shipped face
goes in. `pdf-font`'s `a_bare_cid_keyed_subset_loses_its_name_in_its_font_dicts_too`.

veraPDF 1.30.3 on a tagged PDF/UA-1 page naming `NimbusSans-Regular` and `DejaVuSans`, unembedded,
at nine tenths of Annex D's widths, converted with `quorra-transform archive --to 2b`: the window
drew Nimbus Sans (`CFF `, `fsType` 0x0004) for both, restated and renamed; PDF/A-2b compliant, 144
rules, none failed. UA-1: 105 rules passed, one failed, clause 5's identification, which the
conversion removes because the source did not meet the part it claimed (an unembedded font);
every font rule of clause 7.21 passes. `qpdf --check` clean. Against the base binary, the outputs
for a shipped face restated and for the machine's face at its own widths differ only in the
history's timestamp and the `/ID` derived from it.
