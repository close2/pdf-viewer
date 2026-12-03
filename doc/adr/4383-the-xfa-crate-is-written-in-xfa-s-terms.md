# 4383 — The XFA crate is written in XFA's terms

Session 2513. Status: **accepted**, built. Context: review 2489-Z07; A1607; ADR 4277 (the crate
boundary by its dependency graph); ISO 32000-2 §K.2, §12.7.5.2.3, §12.7.6.3, Table 230.

## Context

`xfa-form` depends on no `pdf-*` crate, but its `datasets` module described `Change` as "a value a
save writes to a field's `/V`", quoted §K.2's writer rule as its reason, and its unkept reasons
said `/V`; five other comments cited ISO 32000 clauses. A viewer taking the crate, A1607's reason
for it, read another program's file format in its API.

## Decision

1. `Change` keeps its five variants, each now stated by the data value it writes: text, the values
   of a `multiSelect` choice list, a button's on value, its off value, and no value. Renaming them
   would move every caller in `pdf-model` and `pdf-formcalc` for no change of meaning.
2. `Kept::unkept` names a field "as the change named it", a SOM expression for an XFAF form
   (XFA 3.3 chapter 2, *Field Names*); the reasons say "value", not `/V`.
3. The PDF half stays where it was built and now says so: `pdf_model::view::writing::xfa_change`
   names §12.7.5.2.3's `Off`, §12.7.6.3's reset and Table 230's `/Opt` as the mapping from a field
   to a `Change`, and `pdf_model::xfa`'s module comment already quotes §K.2's rule.
4. A gate, `xfa_form_boundary`'s `the_xfa_crate_s_documentation_cites_no_iso_32000_clause`,
   refuses a `§`, `ISO 32000` or `/V` in the crate's source outside `lib.rs`, whose comment draws
   the boundary. On main it finds 21 lines.

## Consequences

XFA 3.3's own words about PDF stay: `embedPDF`, a "PDF field name" in chapter 2, a form "inside a
PDF file" on page 158. They are the standard's vocabulary, not this program's.
