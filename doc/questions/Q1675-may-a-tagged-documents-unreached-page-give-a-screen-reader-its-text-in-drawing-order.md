# Q1675 — May a tagged document's page that its structure does not reach give a screen reader its text in drawing order?

Source: review 2481, finding `2481-A05`; A1193, ADRs 1393 and 3993.
Status: **open**. It is answered when
`A1675-may-a-tagged-documents-unreached-page-give-a-screen-reader-its-text-in-drawing-order.md`
exists beside this file.

## Why it needs the owner

A1193 agreed to publish an **untagged** page's text in §14.8.2.5.1's page content order, or in
§12.4.3's article order where threads cover the page. The text carries a sentence saying the order
is the drawing order and not one the author stated. Its "Owes" names untagged pages only, and the
build (ADR 3993) computes the text only when the document states no structure tree at all.

A document that *does* state a `/StructTreeRoot` can still leave a page out of it. It may be tagged
in part, have an untagged page appended, or have a parent tree broken on one page. ADR 1393 gives
such a page a sentence of its own. If the catalog's `/MarkInfo` claims a tagged PDF, the sentence
says the producer left the page's content out. If it does not, the sentence says the structure does
not reach the page. Either way, a screen reader gets **none of the page's text**, neither as names
nor through the caret. That is the situation A1193 ended for untagged documents, and it is
unchanged here because the document states a structure somewhere else.

The same holds, on a smaller scale, for text on a reached page that no element and no artifact
marks.

## Options

1. **Extend A1193 to the unreached page.** Its text follows the existing sentence, in page content
   or article order, with the same disclaimer. The sentence for `marked: true` keeps saying the
   producer left the content out. No structure is invented.
2. **Option 1, and also the unmarked remainder of a reached page.** The text no element or artifact
   covers is added after the structure's elements, in page content order, under a sentence saying
   the structure does not include it.
3. **Neither.** A page the structure leaves out stays silent apart from its sentence, because a
   document that states a structure has chosen what its real content is.

## Recommendation

Option 1. It is A1193's own reasoning applied to the one case its wording did not name, and nothing
is invented. Option 2 is right in principle, but it needs care where marked content without an
`/MCID` sits inside a reached element's range, and it can follow as its own round.
