# 4369 — An archival conversion keeps the PDF/UA claim where every rewrite is neutral to the part

Session 2511. Status: **accepted**, built. Context: `doc/todo/81`; review 2505's fix group
G5-archive (P09, P10); ADR 4346 (the one settlement), whose decision 4 left this open; ISO 14289-1
and ISO 14289-2 clause 5; the owner's PDF/A stance, an elegant remedy first and else a stated loss.

## Context

ADR 4346 made the archive cut ISO 14289's identification from the catalog's packet wherever the
conversion edited the packet, and refuse a file that still claimed a part after a conversion that
changed anything. Almost every conversion edits the packet — it is where `pdfaid` goes — so a
PDF/A conversion of a PDF/UA file lost the claim even where all it did was add `pdfaid`, an output
intent and the extension schema describing `pdfuaid`. And a source that already stated `pdfaid`,
so that the packet was not edited, was refused outright.

## Decision

1. **The classification is one exhaustive match**, `archive::accessibility::bearing`, over every
   `Rewrite`: neutral, or the `Unshown::ArchivalRewrite` naming what it changes and the clauses
   that read it. A new rewrite does not compile until it is classified.
2. **Neutral** is a rewrite that changes nothing ISO 14289 reads, which is: the structure tree
   and the tagging of content (part 1 section 7.1, part 2 section 8.2.2), the text derived from
   fonts and replacement text (part 1 sections 7.2 and 7.21, part 2 sections 8.4.3 and 8.4.5), the
   declared language (part 1 section 7.2, part 2 section 8.4.4), the annotations shown and their
   place in the tree (part 1 section 7.18, part 2 section 8.9), embedded files (part 1 section
   7.11), and `dc:title` and the identification in the packet. The neutral groups are: syntax and
   stream encodings; colour, sampling and screening; entries the base standard defines and the
   part does not read (actions, presentation steps, a reference `XObject`'s target, a signature's
   value); additions to the packet beside the identification (`pdfaid`, extension schemas,
   supplements from `/Info`); rewrites towards the part (`/MarkInfo`, the parent tree rebuilt from
   the tree, `/F` and `/UF`, an optional content `/Name`, font metrics agreed, a `ToUnicode` by the
   glyph-name route); font dictionaries restated as their bytes are; annotation appearances; and
   annotations removed together with their structure (ADR 4371).
3. **Not shown neutral**: a substitute face or a photograph (ADR 4370); a TrueType encoding
   rewritten, from which Unicode may be derived; content written as drawn, removed, appended or
   placed on a page; `/ActualText` removed; a language identifier restated; a hidden annotation
   shown; a packet property cut or the packet replaced; an embedded file removed or derived; and
   a role mapping the operator supplied, because the claim is the producer's and the mapping is
   then the operator's. One bearing depends on the claim: ISO 14289-1 section 6.1 says a part 1
   file's version "may be any value from 1.0 to 1.7", so the header PDF/A-4 writes takes a part 1
   claim. The same sentence says the value "shall not be used in determining whether a file is in
   conformance"; the claim goes all the same, because a file outside the range the part states is
   not one this conversion can show the part was written for.
4. **And the source must meet the part** as `pdfua::check` reads it (`Unshown::PartNotMet`), so a
   claim the input did not keep is not carried, and the copy of a conforming PDF/A source is made
   only where its claim, if any, is met.
5. **Where it is decided**: the prepared packet keeps the identification, and the rewriter cuts
   it (`pdfua::settle_packet`) from whatever the catalog's metadata stream is written as, where
   `accessibility::unshown` names a reason — so the cut also reaches a packet no other writer
   edited. `settle_claim` reads the output back, names the reasons of a removed claim, and still
   refuses the third outcome, which now cannot arise unless the output fails `check` after
   rewrites classified neutral.

## Consequences

- A PDF/UA input converted with only neutral rewrites keeps its claim, and the output is checked.
- Whether the input meets part 1 section 7.21 is not read by `check`, which reads dictionaries:
  a font that is not embedded is answered by the substitution, which takes the claim (decision 3).
- `Unshown::ArchivalConversion` is gone; `PagePhotographed`, `ArchivalRewrite` and `PartNotMet`
  replace it. `pdfua::without_identification` had no user left and is removed.
