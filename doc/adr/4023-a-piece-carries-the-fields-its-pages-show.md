# 4023 — A piece carries the form fields its pages show, and names the rest

Session 2376. Status: **accepted**. Context: `doc/questions/A1227` (the owner, 2026-11-29, option
1); review 2335 findings J01 and J04; ADR 0818 section 2, which this amends; ISO 32000-2
§12.7.3, §12.7.4.1, §12.7.4.2, Tables 30, 224 and 226.

## Context

`split`, `merge` and `pages` carried each source's whole `/AcroForm` field tree. A widget's
`/Parent` reaches its field, the field's `/Parent` and `/Kids` reach the rest of the tree, and
`/Fields` reaches all of it, so a piece of page 1 of a ten-page form held every field of pages 2
to 10, values included, with widgets on no page. ADR 0818 accepted the over-copy and left it to
`optimize`, which cannot remove it: `/Fields` still reaches every object. The standard does not
decide which fields an output of some pages holds — Table 224's `/Fields` is "the document's root
fields", and a field with no widget is still a field — so the question went to the owner.

## Decision

`crate::form_subset` decides per source, once the output's pages are numbered:

- **A field crosses where at least one of its widgets sits on a carried page**, and its
  non-terminal ancestors cross with it, so its fully qualified name (§12.7.4.2) is unchanged. A
  widget sits on a page where that page's `/Annots` lists it (Table 30); `/P` is optional and is
  not read. A field merged with its widget (§12.7.2) is its own widget.
- A kept field whose `/Kids` lose an entry crosses rebuilt with the kids that stay; the
  widgets on pages left behind and the fields that did not cross are refused by the closure walk,
  and any other reference to one (a reset-form action's `/Fields`, say) is written as §7.3.10's
  null and counted.
- `/Fields` and `/CO` are filtered to the fields that cross. In `merge` and `pages`, §12.7.4.2's
  collision test reads only those, so a name two sources share refuses only where both fields
  are on pages the output holds; `/NeedAppearances`' warning counts only sources with fields left.
- **Every field that does not cross is named in one warning per output**, with the count of
  references nulled.
- **An output that holds every page of its source prunes nothing.** A field with no widget at
  all belongs to no page; Q1227 asked about the fields of pages a piece does not hold, and an
  output that holds them all — a rotation, a reordering — is not that case. This is a choice
  the answer does not state, recorded as one.
- A field past `merge::MAX_FIELD_DEPTH`, and an entry written direct where Table 224 asks for a
  reference, cross as stated: neither can be placed on a page by this walk.

**J04** keeps its warning half: `merge` still unions `/NeedAppearances` and names each source
whose producer-drawn appearances a reader may redraw. Constructing the missing appearances under
§12.7.4.3 instead is left in the fix queue's G1.

**Cost**: one walk of each source's field tree per output, linear in the fields. A burst of an
n-page form walks the tree n times, as the closure walk already reads it n times.

Tests: `crates/pdf-transform/tests/form_subset.rs`.
