# 3970 — Every catalog entry a source states has a stated fate in a split or a merge

Session 2350. Status: **accepted**. Context: review 2335 findings J03 and J11; ADRs 0818
section 3, 0862, 0834; ISO 32000-2 Table 29, §7.12, §12.6.4.8, §14.5, §14.13.2.

## The decisions

- **The warning is by difference.** `split` and `merge` named only the entries on their
  `NOT_CARRIED` lists, so an entry on neither list left without a word: `/AA`, `/URI`, `/AF`,
  `/Extensions`, `/NeedsRendering`, `/DSS`, `/PieceInfo`, and `/OpenAction` in `split`. Each
  verb now warns about every source catalog key its own catalog does not state, less the keys a
  reconciliation answers for (`RECONCILED`: the page tree, navigation, structure and, in `merge`,
  `/Version`, `/AcroForm`, `/OCProperties` and `/OutputIntents`). `NOT_CARRIED` stays as the place
  where each reason is written. A key Table 29 does not list is named in its own warning.
- **Every Table 29 key is on exactly one list**, and a unit test in each module checks it. An
  integration test (`tests/whole_file_rewrites.rs`) gives a catalog all 32 entries and asserts
  that each is in the output's catalog or named in a warning.
- **`split` carries `/URI`, `/Extensions` and `/NeedsRendering`.** Each states something about
  content that crosses. `/URI`'s `/Base` is what relative URI actions resolve against, and the
  links cross. `/Extensions` names extensions the content uses, and the content crosses byte for
  byte. `/NeedsRendering` is a claim about the `/XFA` packet, and `/AcroForm` crosses whole.
  `merge` takes `/URI` and `/Extensions` from the first source and leaves `/NeedsRendering`,
  because a merge does not carry `/XFA`.
- **`/AF`, `/AA`, `/OpenAction`, `/PieceInfo` and `/DSS` are left, by name.** §14.13.2 makes a
  catalog `/AF` an association "with the PDF document as a whole", and neither a piece nor a
  merge is that whole: an invoice's data file describes every page of it. `/AA` and `/OpenAction`
  are actions the producer attached to that file. `/PieceInfo` is private to its producer and
  dated against the source. `/DSS` holds validation data for signatures, and no signature crosses
  (ADR 3969). The review suggested carrying the `/AF` entries whose file specifications cross. That
  is not taken, because the association is a claim about the document and not about the file.
- **A first-wins entry that a later source states differently is named (J11).** This covers
  `/Lang`, `/ViewerPreferences`, `/PageLayout`, `/PageMode`, `/URI` and `/Extensions`. Values are
  compared across the two documents by `same_value`.

## Cost

A split of a richly built catalog now reports more lines. Every line names something the piece
does not say, which is the information RFC 0002 section 6.1 asks for.
