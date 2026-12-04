# 4429 — A redaction writes a sequence it emptied as an artifact, and prunes the structure that named it

Session 2520. Status: **accepted**, built. Context: `doc/questions/A1767` (option 1), review 2505's
P08, `doc/todo/81`; ISO 32000-2 §12.5.6.23, §14.7.5.2 to §14.7.5.4, §14.8.2.2.2 (Table 363), §7.3.10;
ISO 14289-1 section 7.1; ISO 14289-2 sections 8.2.2, 8.3.1 and 8.9.2.4.17; ADR 3725 (what the
removal restates of the structure tree), ADR 4371 (the archive's pruning of a removed annotation).

## Context

A redaction took the marks of a marked-content sequence and left the sequence, its `/MCID` and the
structure element naming it in place. The element then stood for nothing the page shows, without
the description ADR 3725 rightly took from it, so the output could not keep a PDF/UA claim, and
every redaction of a claiming document dropped the claim (`RedactedContentUnreconciled`).

## Decision

1. **The content walk counts what a sequence made and what of it went** (`redact::marked`): each
   glyph, each path painted, each shading, each image (inline or an `XObject`); a path counts as
   gone where no piece of its fill or its stroke survives the cut, and an image where one region
   holds its placed unit square, so that every sample's centre is in it and every sample is
   destroyed. A sequence whose every mark went, that made at least one, is *emptied*.
2. **An emptied sequence of the page's own content is written as an artifact**, its operator and
   property list replaced whole (the `/MCID` and any `/Alt`, `/ActualText`, `/E` go with them): in a
   PDF 2.0 file `/Artifact <</Type /Pagination /Subtype /Redaction>> BDC`, Table 363's subtype
   "(PDF 2.0)" that should appear "only when the Type entry has a value of Pagination", and in an
   earlier file `/Artifact BMC`. What it may still draw — an image whose samples were destroyed —
   is the redaction's mark, which ISO 14289-2 section 8.9.2.4.17 NOTE 1 calls a redaction "itself".
   A sequence in a form's stream is not rewritten (the form is drawn by other placements, ADR
   1363), nor one inside a sequence a structure element names (an artifact inside real content).
3. **The structure walk the redaction already makes** (`traces::walk`, once) takes out of each
   element's `/K` every content item that names nothing the output holds: a marked-content
   reference to an emptied sequence, and an object reference to an annotation the removal took.
   An element left with no content item and no element below it is pruned from its parent's `/K`,
   upward, unless it states an `/ID` (the `/IDTree` names it), in which case it stays with no
   `/K`, as ADR 4371 writes one. A pruned element that is an object of its own is written as the
   null object, so every parent-tree entry naming it names nothing (§7.3.10); a page's parent-tree
   array keeps its length, since its positions are the stream's `/MCID`s.
4. **The claim is kept** where nothing else is left unshown (ADR 4430 and ADR 4431 say what is).

## Why not `archive::removed_structure`

The brief asked for one walk. The redaction already walks the whole tree to restate the elements
whose content it reached (ADR 3725), with each element's place and container, so the pruning is
read from that walk rather than from a second one. `removed_structure` answers a different
question — which annotations a writer removed — on dictionaries the archive writes, and it knows
no marked-content reference; widening it would have meant two walks of the tree in this verb.

## Cost

A sequence partly emptied keeps its `/MCID` and its element, as before. A form's sequence taken
whole stays tagged and empty, which no clause forbids. An element the removal split for a form's
copies (ADR 3925) still takes the claim as `RedactedContentUnreconciled`, because this verb does
not show its new elements meet the part.
