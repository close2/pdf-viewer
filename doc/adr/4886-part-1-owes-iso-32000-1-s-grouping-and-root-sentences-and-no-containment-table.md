# 4886 — Part 1 owes ISO 32000-1's grouping and root sentences, and no containment table

Session 2585. Status: **accepted**. ISO 14289-1 section 7.1; ISO 32000-1:2008 14.8.4.2, 14.8.4.3.5,
14.8.4.4.2, 14.8.4.4.3, Tables 322 and 333.

## Context

Part 1 section 7.1 asks that "All real content shall be tagged as defined in ISO 32000-1:2008,
14.8". ISO 32000-1 has no Annex L. Record 2547 left "the nesting rules of ISO 32000-1 §14.8.4"
unread. ADR 4642 had already read the table, list and table-of-contents descriptions of Tables 333,
336 and 337.

## Decision

The rest of ISO 32000-1's §14.8.4 was read for sentences that bind nesting. Two are requirements,
and `pdfua::nesting` now reads both for part 1:

- **14.8.4.2**: "Grouping elements shall be used solely to group other structure elements; they are
  not directly associated with content items." A type of Table 333 (after role mapping) that holds a
  marked-content sequence or an object reference as its own child is reported (`HOLDS_CONTENT`).
  Table 333's types are `Document`, `Part`, `Art`, `Sect`, `Div`, `BlockQuote`, `Caption`, `TOC`,
  `TOCI`, `Index`, `NonStruct` and `Private`.
- **14.8.4.2**: the structure tree root "shall have only one child in its K (kids) array". A root
  with more than one top-level element is reported (`NOT_ONE_TOP_LEVEL`). **A root with none is
  not**: Table 322 makes the root's `/K` optional, so an empty tree is one the base standard
  admits. The "single top-level element" sentence is read as a limit on how many, not as a demand
  for one.

**Nothing else binds, and the standard says so**: 14.8.4.3.5 says "Tagged PDF does not enforce any
strict rules regarding the order and nesting of elements using the standard structure types". Its
guidelines (the descendants of grouping elements "should be BLSEs") are recommendations.

**Not read: Link and Annot children.** 14.8.4.4.2's and 14.8.4.4.3's lists ("other ILSEs (except
other links)", "(except other annotations)") say what "may be children". They are permissions with
a stated edge, and no "shall" frames them. Table 337 is different: it is under "shall be used for
organizing the content of tables" (14.8.4.3.4), which is why ADR 4642 reads it. So a `Link` inside
a `Link` stays unread under part 1. If a later reading treats those lists as closed, that is a
change to this ADR.

## Consequences

A part 1 file whose `Div`, `Sect`, `Caption` or `Document` holds a marked-content sequence directly
now fails 7.1. veraPDF's PDF/UA-1 profile has no such rule, so the corpus walk counts the inputs
that newly fail while veraPDF passes them. Each of those is the clause's verdict, not a reason to
narrow the rule (`CLAUDE.md` principle 5).
