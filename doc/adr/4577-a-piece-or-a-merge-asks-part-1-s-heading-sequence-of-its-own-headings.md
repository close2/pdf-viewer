# 4577 — A piece or a merge asks part 1's heading sequence of the headings it carries

Session 2543. Status: **accepted**, built. Context: `doc/todo/81` section 4 step 2; ADR 4346 (the
one settlement); ADR 4357 (split, merge and pages carry the packet); ISO 14289-1 sections 7.4.2,
7.4.3 and 7.4.4; ISO 14289-2 section 8.2.5.12.

## Context

ADR 4357 let every `split` piece keep the source's claim, because a piece "does nothing the part
reads that the source did not". The corpus gate (ADR 4581) found the exception: 129 pieces over
the PDF/UA samples kept a part 1 claim that veraPDF failed on rule 7.4.2-1. Section 7.4.2 is a
rule about a *sequence*: "If any heading tags are used, H1 shall be the first", and a descent
"shall not skip an intervening heading level". A piece that begins inside a chapter begins at an
`H2`; a merge of a page range can too. The source met the clause; the piece does not.

## Decision

1. `pdf_model::pdfua::numbered_sequence_met` reads the clause: each level at most one deeper than
   the one before, the first following a level 0; a return to a shallower level is free (the
   clause's NOTE 3). `Headings::numbered_levels` lists a document's levels in §14.7.2's depth-first
   order, and `check` reports `Unmet::HeadingSequence` for a part 1 document that uses no generic
   `H` (section 7.4.2 binds documents "that are not strongly structured").
2. The carry lists the levels the *output* holds, in its order (`Carry::numbered_headings`, each
   element's type read through its own source's role map). `split` settles the packet per piece
   with `Unshown::HeadingSequence` where the piece's sequence fails; `merge` (and `pages`, its
   engine) adds it to its `unshown` list.
3. **No renumbering.** A heading's level is the producer's statement of where the heading sits;
   changing `H2` to `H1` would make the piece say something its producer never said. The loss is
   stated instead, the same rule PDF/A conversion follows.
4. Part 2 is not asked: its section 8.2.5.12 NOTE 2 says it does not include such a requirement.

## Cost

A per-page split of a weakly structured part 1 document keeps the claim only on pieces that start
at an `H1`. That is the clause, and the report says so for each piece by name.
