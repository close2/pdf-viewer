# Q1227 — Does a piece carry the form fields of pages it does not hold?

Source: round 2335, review `doc/reviews/2335-assembly-suite-audit.md`, finding 2335-J01.

## What is being asked

Today, `split`, `merge` and `pages` carry each source's whole `/AcroForm` field tree. A piece of
page 1 of a ten-page form therefore holds every field of pages 2 to 10. Each of those fields keeps
its value and its widgets, but the widgets sit on no page. ADR 0818 accepted this over-copy and
said `optimize` would remove it. It does not, because the catalog's `/AcroForm /Fields` still
reaches those objects.

Pruning them is a choice the standard does not make for us. Table 224 makes `/Fields` "the
document's root fields", and a field with no widget is still a field. But it is the difference
between a split that hands on only what was selected and one that hands on every value in the
form. That is why it is put to you rather than decided in a round.

## The answers

1. **Prune, and report** (the recommendation). Keep a field only where at least one of its
   widgets is on a carried page. Keep its non-terminal ancestors, filter `/CO` to match, and name
   every pruned field in the report. The collision check then runs only over the kept fields.
2. **Carry, and warn.** Keep today's output, and add a warning that names each field whose widgets
   were all left behind.
3. **Carry silently**, as today.

## What the tree does meanwhile

It carries every field, as in answer 3. No round changes this before the answer.
