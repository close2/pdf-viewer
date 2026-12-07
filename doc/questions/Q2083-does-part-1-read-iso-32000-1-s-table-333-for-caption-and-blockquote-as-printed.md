# Q2083 — Does part 1 read ISO 32000-1's Table 333 for `Caption` and `BlockQuote` as printed?

Source: round 2585, ADR 4886.

## Where it stands

ISO 14289-1 section 7.1: "All real content shall be tagged as defined in ISO 32000-1:2008, 14.8."
ISO 32000-1:2008 14.8.4.2: "Grouping elements shall be used solely to group other structure
elements; they are not directly associated with content items." Table 333 lists twelve grouping
types, and two of them are `Caption` ("A brief portion of text describing a table or figure") and
`BlockQuote` ("A portion of text consisting of one or more paragraphs attributed to someone other
than the author"). ADR 4886 reads the sentence for all twelve. So a part 1 `Caption` or `BlockQuote`
that holds its text as a marked-content sequence, and not inside a `P`, is refused.

The PDF/UA walk counts what that costs. 36 inputs veraPDF reads as meeting part 1 are now refused
by this rule: 31 for a `Caption`, 5 for a `BlockQuote`. Most of them are veraPDF corpus `pass`
files, among them `5-t01-pass-a` and `7.1-t05-pass-a`. veraPDF's PDF/UA-1 profile has no such rule.
ISO 32000-2 lists neither type among its grouping types (§14.8.4.4). Annex M leaves `BlockQuote`
out of the PDF 2.0 namespace, and §14.8.4.8.4 describes `Caption` on its own. But part 1 binds ISO 32000-1:2008 by
edition.

## The question

1. **Keep ADR 4886 as written** (*recommendation*): the sentence is a "shall", Table 333 names both
   types, and part 1 cites the 2008 edition. A file that wraps its caption text in a `P` meets the
   rule at no cost to a reader. The 36 inputs are recorded disagreements, as ADR 4866's are. It may
   be raised with the PDF/UA working group if the owner wants that.
2. Read `Caption` and `BlockQuote` as ISO 32000-2 classifies them, and exempt them. That would
   take a later edition's classification as the meaning of the earlier one, which principle 5 asks
   to argue and not to assume.

## Meanwhile

The tree does option 1. The walk prints each input, and nothing else depends on the answer.
