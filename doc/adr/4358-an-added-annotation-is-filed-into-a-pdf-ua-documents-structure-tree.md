# 4358 — An annotation we add is filed into a PDF/UA document's structure tree

Session 2509. Status: **accepted**, built. Context: `doc/todo/81`; review 2505's fix group
G2-in-place-annotations (P02, P03); ADR 4346 (the one settlement); ISO 14289-1 sections 7.18.1 and
7.18.3; ISO 14289-2 sections 8.9.2.1, 8.9.3.2 and 8.9.3.3; ISO 32000-2 §14.7.5.3, §14.7.5.4 and
Table 368.

## Context

The viewer's save, its fresh copy and `attachments --attach --to-page` append an annotation by
§7.5.6's update. ADR 4346 made each of them remove the PDF/UA claim when they did, because none
filed the annotation into the structure tree: part 1 section 7.18.1 says "Annotations shall be
represented in the structure tree in correct reading order", part 2 section 8.9.2.1 that they "shall
be included in the structure tree unless explicitly excluded", and part 1 section 7.18.3 asks every
page with an annotation for `/Tabs /S`.

## Decision

1. **One function, `pdf_model::pdfua::file_annotation`**, files an annotation already in an
   update's replacements into the tree in the same update: a new element of Table 368's type
   (`Annot`; `Link` for a link and `Form` for a widget, which `Annot` "shall not be used for"),
   whose `/K` is Table 358's object reference; the annotation's `/StructParent` at §14.7.5.4's next
   key, the parent tree's entry for it (a new leaf after the others where the root has `/Kids`)
   and `/ParentTreeNextKey` past it; and `/Tabs /S` on a page that states no order. It reads every
   object as the update will leave it and writes nothing unless it can write everything.
2. **Where the element goes** is part 2 section 8.9.3.2's "as close to the annotated content as
   possible, as … a child or sibling of the applicable structure element enclosing the real
   content". The function is not told what is annotated, so the element is the next sibling of
   the last element the page's own marked content belongs to — the end of that page in the tree's
   order — climbed out of any table, row, list, list item, table of contents, ruby or warichu
   above it, because Annex L's Table L.2 admits no `Annot` among their children (veraPDF's UA-2
   "TR shall not contain Annot" found the first form of this); on a page with no tagged content,
   the last child of the root's only element (part 2's `Document`), or of the root.
6. **A file attached on a page states `/AFRelationship /Unspecified`**: part 2 section 8.9.2.4.10
   requires the entry, and Table 43 says "Unspecified shall be used when the relationship is not
   known". `pdfua::check` reads it for part 2.
3. **Filed only where the document claims a part.** The parts are what require it; a document
   that is tagged and claims nothing keeps the structure its producer wrote.
4. **The description stays the person's.** Part 1 section 7.18.1: "Any annotation that does not
   have a Contents key in its dictionary shall have an alternative description". A note's text is
   its `/Contents`; a highlight a person made states none, and this program does not compose one,
   so the claim goes with `Unshown::AnnotationUndescribed`. `attachments --to-page` gives the
   annotation `/Contents` by `filing::tree_description`'s rule — the caller's description, else the
   file's name — which is the caller's text.
5. **`pdfua::check` reads the filing**: an annotation's `/StructParent` must name, through the
   parent tree, an element whose `/K` references it (`Unmet::AnnotationMisfiled`), and part 1's
   annotations need `/Contents` or the element's `/Alt` (`Unmet::AnnotationUndescribed`).

## Cost

The placement is a choice, written down: an annotation drawn over the middle of a page is read
after the page's last element. A host that knows the selection could name the enclosing element;
none passes it yet. A page that states `/Tabs` other than `S` keeps it, and part 1 then stays
unmet there as it was in the input.

## Tests

`crates/pdf-model/src/pdfua/tests.rs`: `a_note_added_by_the_viewer_is_filed_and_keeps_the_claim`,
`a_highlight_without_contents_is_filed_and_named`, `a_note_on_a_table_is_filed_beside_the_table`; `crates/pdf-transform/tests/pdf_ua_claim.rs`:
`a_file_attached_on_a_page_is_filed_and_keeps_the_claim`.
