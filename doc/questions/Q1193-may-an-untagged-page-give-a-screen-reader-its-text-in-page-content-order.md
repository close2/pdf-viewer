# Q1193: May an untagged page give a screen reader its text in page content order?

Asked by round 2325 (review 2325, finding 2325-Y14). This blocks nothing. Until it is answered, an
untagged page publishes one sentence saying the document states no structure, followed by its form
fields, and no text.

## The situation

`doc/todo/31` records this as decided, not owed: an untagged page gets no invented structure,
because reading order is what §14.7 exists to state, and a guess would be presented where a person
expects the author's answer. The decision is about *logical* order. ISO 32000-2 §14.8.2.5.1 also
defines a second order: "Page content order shall be defined by the sequencing of graphics objects
within a page's content stream". §12.4.3's article threads state a reading order for documents
that have no structure. Neither order is a guess. The same text in the same order is already what
a sighted reader selects and copies. Today a screen-reader user can read none of an untagged page,
and the tree's own comment counts 885 of 974 corpus documents as untagged.

## The options

1. **Publish the page's text in page content order** (or in article-thread order where the
   document's `/Threads` covers the page) as text runs under the page node, so the caret interface
   works. Change the sentence to say the text is in the order the page draws it, which the
   document's author did not state as a reading order. Add no structure: no paragraphs, headings
   or roles are inferred.
2. Keep the decision as it stands, and record in an ADR that §14.8.2.5.1's page content order was
   weighed and refused, with the reason.

## Recommendation

Option 1. It invents nothing the specification does not define, it says which order it is in, and
it gives a person who cannot see the page what a person who can see it can already select. Option
2 leaves most documents silent to the people tagging exists for.
