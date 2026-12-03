# 4346 — Every writer settles the PDF/UA claim in one place: kept, or removed with the loss named

Session 2507. Status: **accepted**, built. Context: `doc/todo/81`; review 2505's fix group
G1-ua-identification (P01) and G3 (P04, P05, P06); ISO 14289-1 and ISO 14289-2, clauses 5, 6.2,
§7.1 / §8.11; `CLAUDE.md` principle 3's "the policy is asked once, in a place a host can supply".

## Context

Review 2505 found that no crate read the PDF/UA identification. Whether an output still claimed
PDF/UA was a side effect of what each writer did with the catalog's `/Metadata`: the rewriting
verbs always dropped it, every other writer always kept it, whatever it had done to the tagged
content. `doc/todo/81` rules out the third outcome — a file that claims a part it no longer meets.

ISO 14289-1 clause 5 and ISO 14289-2 clause 5 put the identification in the catalog's XMP packet
under one namespace (`http://www.aiim.org/pdfua/ns/id/`), `pdfuaid:part` in both and part 2's
`pdfuaid:rev` beside it, and both say the values "do not determine conformity … by themselves".
So it is a claim, and a writer is answerable for whether it is still true.

## Decision

1. **One reader and one decision, in `pdf_model::pdfua`.** `Claim::of` reads the identification
   through the namespace, never the prefix. A writer states, as a list of `Unshown`, what it did
   that it cannot show keeps the part. It then asks once: `settle_update` for a §7.5.6 update,
   `settle_packet` for a writer that edits the packet, `not_carried` for one that writes no packet,
   and `carried` for one that keeps the packet and changes nothing the part reads. The answer is a
   `Settlement`: `Kept`, `Removed` with the reasons and how the claim left, or `Unclaimed`. **There
   is no fourth answer.**
2. **Removal cuts the identification and nothing else.** `xmp::remove` takes out the four Table 1
   properties and keeps every other byte of the producer's packet, `dc:title` included. If the
   packet cannot be edited, an empty packet takes its place (`How::WholePacket`), and the loss says
   the whole of the metadata went. ISO 32000-2 §7.3.8.1 makes every stream indirect, so the
   catalog's packet always has an object to replace in an update.
3. **Each writer's answer today**:

   | writer | settles | why |
   |---|---|---|
   | `split`, `merge`, `pages` | removed (`not_carried`) | `/Metadata` is in `NOT_CARRIED`; carrying it is G6 |
   | `optimize` | kept | review 2505: the reachability and image passes keep the tree and every `/Alt` |
   | `update` DeletePage | removed | stale elements stay (2370-T06) |
   | `update` InsertPages, ReplacePage | removed | carried pages' marked content is outside the tree (P06) |
   | `update` SetInformation | kept, or removed where `dc:title` is removed or emptied | part 1 §7.1, part 2 §8.11.1 (P05) |
   | `attachments --attach` to the tree | kept, with `/Desc` written from the name | P04, ADR 2812 |
   | `attachments --attach --to-page` | removed | the annotation is outside the tree (P03) |
   | `attachments --remove` | kept | nothing another home reaches is freed |
   | `redact` | removed wherever a page was redacted | P07; Q1767 decides what a wholly removed Figure does |
   | `archive` | removed wherever the conversion edits the packet; a copy of a conforming source keeps it | P09, P10 |
   | the viewer's save and fresh copy | removed where an annotation was added, else kept | P02 |

4. **The archive settles from the file it wrote.** Its packet writer cuts the identification
   wherever it edits the packet, and `settle_claim` reads the output back. A converted file that
   still claims PDF/UA after a conversion that changed something is refused, so the third outcome
   is a refusal and is never written. Keeping the claim through a conversion whose every rewrite
   is shown neutral to the part is G5's work.
5. **The loss is said where a person reads.** `Report::accessibility` carries one settlement per
   output with its typed reasons, the JSON report states it, `quorra-transform` prints
   `accessibility: <output>: <loss>`, and the viewer's save reports it as an `Event::Reported`.
6. **This module's own check** (`pdfua::check`) reads what a document's own dictionaries decide:
   the identification, the structure tree root and `/MarkInfo`, `dc:title` and `/DisplayDocTitle`,
   part 1's §7.18.1 annotations and the tab order, and the file specifications. It does not read
   content streams, so whether all real content is tagged is answered by the writer's `Unshown`
   and not by the check. veraPDF stays evidence about this reading.

## Consequences

- No output of this tree claims a part of ISO 14289 that its writer did not show it kept.
- A PDF/UA document loses its claim more often than it would if each writer carried and reconciled
  the tree. Each `Unshown` names the fix group that would let the claim stay: G2 files an added
  annotation into the tree, G4 prunes redacted elements, G5 reconciles the archive's rewrites, and
  G6 carries the packet through the rewriting verbs.
- `Report` and `view::Written` each gain a field. `fuzz/` is checked.
