# 4266 — A merged form's text default is no check box's appearance

Session 2457. Status: **accepted**. Context: `pdf-transform`'s `merge` (Table 224 reconciled entry
by entry), ADR 4264 (the same machine's references).

**What turned.** `pdf-transform`'s `foreign_corpus` fails on main: after `merge`, `poppler` draws
`checkbox_no_appearance.pdf`'s page differently from the source's (mean 0.891, worst tile 7.473).
No commit turned it. `quorra-transform merge` with `doc/PDF20_AN001-BPC.pdf` as the second source,
drawn by `pdftoppm` at 72 dpi against the source, differs at 7f1f3f15f (2026-10-25), at 1f31c23d9
and on main alike: the merge has carried the second source's `/DA` as the merged form's since
before the walk's held list was last written, and the list was written against `poppler` 26.08.0
(ADR 0852), where this machine has 25.03.

**The difference, isolated.** The source states `/NeedAppearances true`, two `/Btn` widgets with
no `/AP` and no `/DA` anywhere. The merged `/AcroForm` carries `/DA (/Helv 0 Tf 0 g )` from the
second source. Blanking that one entry in the merged file makes `poppler`'s page byte-identical to
the source's; replacing its font by `/ZaDb` does not. So `poppler` 25.03 builds a check box's
appearance from the form's default appearance string.

**Verdict: the reference's.** Table 224's `/DA` is "(Optional) A document-wide default value for
the DA attribute of variable text fields (see 12.7.4.3, "Variable text")", and a check box holds
no variable text, so the merged file states the same thing about these two fields that the source
did. The merge is right to keep a document-wide default for the second source's text fields, and
nothing in the clause asks it to withhold the entry from a document whose other fields are buttons.
Held in the walk's `HELD` with that clause.
