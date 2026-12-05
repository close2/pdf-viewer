# 4602 — A page an update takes out takes its structure with it

Session 2546. Status: **accepted**, built. Context: ADR 4601; review 2370-T06; ADR 4371 (the
archive's rule for removed annotations); ISO 32000-2 §7.5.6, §14.7.5.4, Tables 355, 357 and 358.

## Context

`update DeletePage` and `ReplacePage` freed the page and left its elements naming it, so both
settled the claim with `DeletedContentStillTagged` whatever the document held.

## Decision

The update takes the page's content out of the holder's tree in the same appended section:

- an integer marked-content identifier whose element's `/Pg` is the page, a marked-content
  reference or object reference whose `/Pg` (or, absent one, its element's: Tables 357 and 358
  make an item's own `/Pg` override its element's)
  is the page, and an object reference to one of the page's annotations, leave the `/K` holding
  them;
- an element left holding nothing leaves its parent, upward; one stating an `/ID` stays without
  `/K`, because the `/IDTree` names it (ADR 4371's rule);
- the parent tree loses the page's entry and its annotations', and every array naming an element
  that went holds §7.3.10's null in its place, so every other identifier keeps its index.

The element dictionaries are replaced only where their `/K` changed. Where the tree cannot be
read within the walk's bounds the edit keeps its old answer, the named loss.

## Tests

`a_replaced_page_takes_its_structure_out_and_keeps_the_claim`,
`a_deleted_page_takes_its_structure_out_and_keeps_the_claim` in `pdf_ua_claim.rs`.
