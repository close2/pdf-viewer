# 4458 — The field table is walked once per document

Session 2524. Status: **accepted**. Context: review 2496's B09, review 2498's R07, ADRs 1653, 2448,
the owner's `doc/questions/A1744`.

**The decision.** `view::field_table` keeps, in `Document::derived`, `/Fields`' own walk (the form
dictionary, the table and the fields entered) and the every-page table. `Omitted::Listed`,
`OnPage` and `Calculation` start from a copy of the first and add their own recovery;
`EveryPage` is the second. `view::field_of_widget` answers a widget's field from an index made
once beside the every-page table, which `viewer-core`'s focus and pointer routes use instead of
walking every page's `/Annots` and scanning the table per event.

**Why a memo.** The table is a function of the bytes alone, and it was rebuilt on every frame and
every focus change; a memo bounds it better than an allowance, and A1744 forbids a numeric node
allowance on the field tree.

**Costs.** The table held for the document's life, and one copy of the listed table per page
asked; where two names reach one widget the first in name order answers, as the scan did.
