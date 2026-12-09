# 5493 — A filled field's font drawn from a machine's face is given that face, fitted where its licence allows

Session 2661. Status: **accepted**. ADRs 0270, 0358, 2548, 2773, 2789, 4989, 5118, 5149, 5341,
5469; `doc/questions/A2116`; ISO 32000-2 §9.6.2, §9.8, §9.9 (Tables 124 and 125); ISO 14289-1
sections 7.21.4.1 and 7.21.5; ISO/IEC 14496-22's `OS/2` (`fsType`) and `name` tables; Adobe
Technical Note #5176.

## Context

ADRs 5341 and 5469 give a filled field's unembedded simple `/DA` font a copy of the shipped face
fitted to the producer's widths, so a document claiming PDF/UA keeps the claim. Where the window
draws the font from a face of this machine's instead (ADR 0270: a name the shipped faces do not
answer and the machine does), `for_an_unembedded_font` refused with `AnotherFaceIsDrawn`, and the
save removed the claim as `FieldFontNotEmbedded`. On this VM that is every simple font named
outside the fourteen: the URW Nimbus faces answer each family first.

A2116's answer (option 3) is the construction: embed the face the window drew, fitted to the
producer's widths, renamed as this program's own so the licence is kept.

Two facts of a machine's face differ from a shipped one's:

1. **Its licence is its own.** ADR 2773 reads it from `OS/2` `fsType` alone: installable, editable
   and preview-and-print embedding admitted, §9.9.1 making viewing and printing the use of every
   embedded program; restricted-licence and bitmap-only faces refused. That reading is the
   vendor's statement and the only one the bytes carry.
2. **The names its licence reserves are not stated anywhere.** Liberation's OFL reserves
   "Liberation", which `modified_name::liberation` replaces (A550). Another OFL face reserves the
   names its own holder chose, and the Bitstream Vera licence DejaVu descends from reserves
   "Bitstream" and "Vera"; no `name` record says which.

## Decision

1. **The face embedded is the face drawn, by its bytes**, taken from the font as the window loaded
   it (`LoadedFont::substitute_program`), as ADR 2773 takes it. `shipped_program::drawn` tells a
   machine's face from the shipped one by those bytes.
2. **The licence is asked first.** A machine's face whose `fsType` is restricted or bitmap-only is
   refused as `NotEmbedded::EmbeddingForbidden`, which replaces `AnotherFaceIsDrawn`. The save
   then removes the claim as `Unshown::FieldFontEmbeddingForbidden`, which says why: the reason is
   the vendor's restriction rather than this program's, and no reader's level turns it off.
3. **At its own widths and no scale, the face goes in unmodified**, under its own names: nothing
   was modified, and the `fsType` admitted embedding it.
4. **Otherwise it is fitted by the shipped faces' construction**, `fitted::machine_face`: scale,
   restate the shown glyphs' advances, rename, measure (`fitted::face`'s order, one private
   `fitted_and` for both). The rename is `modified_name::own`: every identity record of the
   `name` table — family, unique, full, PostScript, typographic, compatible full, CID, WWS family,
   variation prefix — states `QuorraText`, in its record's own encoding; the subfamily and its
   typographic and WWS forms stay, because they name a style; copyright and licence records stay,
   as the OFL's condition 2 asks. An OpenType face's `CFF ` table names the face too, in its Name
   INDEX and its Top DICT's `FullName` and `FamilyName` strings; those are written over with
   `QuorraText` cut or repeated to each string's own length, so that no offset the table states
   moves. **The cost**: a copy of a face whose licence reserves no name loses names it could have
   kept. No record distinguishes the two, so the copy keeps none.
5. **Table 124 decides the key** as for any face: a `glyf` face under a `TrueType` dictionary's
   `/FontFile2`; an OpenType face whose `CFF ` table has no CIDFont operators, with its `cmap`,
   under a `Type1` dictionary's `/FontFile3 /OpenType` (the row's third bullet), the dictionary
   restated where it was `TrueType`. A CID-keyed `CFF ` face has no row under a simple dictionary
   and is refused as `NotDescribed`.
6. **Held to the window, read back**, as ADR 5341 holds a shipped copy: loaded by `LoadedFont`,
   each shown code the same glyph at the bit-identical width, its program advance within 1/1000
   unit (ISO 14289-1 section 7.21.5), its outline within `fitted::draws_as_written`'s distance.

## What is retired

ADR 5469's sentence "`FieldFontNotEmbedded` remains for a font drawn from a machine's face, and for
two shown codes reaching one glyph at two widths" holds now for the second case only, and for a
machine's face only where its `fsType` forbids embedding, which is named on its own.

## Witnesses

pdf-model `tests/machine_face_fitted.rs`, its own binary because it turns the machine's fonts off
and arms `pdf_font::provider` with the repository's synthetic fixtures (`fixtures/opentype-selection`),
so no machine's catalogue is read: the `glyf` fixture and the OpenType `CFF ` fixture each drawn
fitted at widths of 400 against advances of 500, each saved with the claim kept, the copy naming no
face and drawing what the window drew; and the `glyf` fixture restated to `fsType` 0x0002, refused
with the claim removed as `FieldFontEmbeddingForbidden`. The first two failed on the tree without
the change with the claim removed as `FieldFontNotEmbedded`. pdf-font: `modified_name`'s
`a_face_whose_reserved_names_are_unread_keeps_no_identity_and_keeps_its_style_and_notices` and
`an_opentype_cff_face_loses_its_name_in_its_cff_table_too`. ADR 4989's test, which drew a Times
whose `/Differences` named a Cyrillic glyph from whichever machine face had one, now stands on the
shipped face alone: a Times whose code 97 names `A` as 65 does, `/ToUnicode` making it `a`, at two
widths, so "Aa" shows one glyph at two widths, refused on every machine.

veraPDF 1.30.3 UA-1 on `PDFUA-Ref-2-10_Form` with its `/DR` font restated as `DejaVuSans`
(TrueType) and `NimbusSans-Regular` (Type1) by name alone at widths all 400, `example.text.text`
filled "Jane Doe": the window drew Nimbus Sans (OpenType `CFF `, `fsType` 0x0004) fitted at 0.72;
the claim kept, a `/FontFile3 /OpenType` written, compliant, 106 rules, none failed; `qpdf --check`
clean (the session worked in `r2661/vera/`).
