# 6742 — A signature widget outside any form is no field, and veraPDF's permissions witness fails

Session 2817. Status: **accepted**. Context: ADR 6437 (the row, whose account of the witness this
corrects), ADR 1003. Code: `crates/pdf-archive/src/table/interaction.rs`
(`signatures_use_signature_fields`'s comment; its behaviour does not change). Test:
`a_signature_widget_outside_any_form_holds_no_signature`.

## The census

This round's conversion census found one source written at 2b in round 2756's run and refused now:
veraPDF's `PDF_A-2b/6.1 File structure/6.1.12 Permissions/veraPDF test suite 6-1-12-t01-pass-a`. It
already conformed then, so nothing was rewritten. Since `signatures/signatures-use-signature-fields`
became checked (ADR 6437), the file fails that row at one place. The converter answers that row by
removing the signature value, the loss `signature-assertion`, and the default run does not
authorise it.

## The reading

The file's catalog names a `UR3` signature in `/Perms`. The only dictionary pointing at it is a
widget with `/FT /Sig` and the signature as its `/V`, named by a page's `/Annots`. The catalog states
no `AcroForm`. ISO 32000-2 §12.7.3 defines a document's interactive form as the dictionary the
catalog's `AcroForm` entry refers to, and §12.7.4.1 makes a field a field of that form. A widget
outside every form is therefore no field, and the signature is the value of none. ADR 6437 called
this witness agreement, and that was wrong: the row fails it, veraPDF passes it, and the clause
settles the disagreement in the row's favour. veraPDF's verdict is evidence about our reading, not
a target.

## Decision

- The row stands, and so does the refusal. The comment that called the witness agreement now
  describes it, and a unit test pins a signature held only by a widget outside any form as a
  finding.
