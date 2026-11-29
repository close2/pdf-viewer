# 3972 — The losses a form flag or a name tree causes are named

Session 2350. Status: **accepted**. Context: review 2335 findings J04 and J12; ADR 0862;
ISO 32000-2 Table 224, §7.9.6, §7.7.4 Table 33.

## The decisions

- **J04: a merge that writes `/NeedAppearances true` names every other source whose fields
  cross.** The union stays. Table 224 makes the flag a claim about the whole document, and a
  merged document has not provided every appearance if one source had not. Its effect falls on
  the other sources, though: a reader is asked to construct the appearance of every widget, so
  appearances their producers drew may be replaced. A warning on each such source says so. The
  review's fix was to construct the missing appearances under §12.7.4.3 and write the flag
  false. That fix is left for the form-subset group (G1). The group waits on the owner's Q1227,
  and building appearances for fields the merge may later prune would be building them twice.
- **J12: `split` names what it leaves in each name tree.** Destinations are still counted,
  because each is one of many anchors. Every other category, `/EmbeddedFiles` and `/JavaScript`
  among them, is named with its keys (the first ten, then a count). A category Table 33 does not
  list is named whole. A piece that lost an invoice attachment now says which.

## Cost

More report lines on a split of a document with attachments or scripts. Each line names one
thing a piece does not hold.
