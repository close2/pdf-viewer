# 3964 — The search elsewhere reads every stream that does not draw a page, and says what it could not

Session 2348. Status: **accepted**. Context: ADRs 3725, 1196, 3861; review 2324 findings D06,
D07, D08, D15 and D16; ISO 32000-2 §12.5.6.23, §7.11.4 Table 44, §9.4.3.

## The decisions

- **D07.** `traces::survivors` used to decode only streams whose `/Type` is `/Metadata` or
  `/EmbeddedFile`. It now decodes every stream it reaches except four kinds. The first two draw
  the pages: a `/Contents` stream, and anything reached through `/XObject`, `/Pattern`,
  `/Shading`, `/CharProcs` or `/ColorSpace`. The other two hold no words: an image, a font
  program (`/FontFile*`) and a `/Thumb`. The kind is read from the stream's first path from the
  catalog. Table 44 makes an embedded file stream's `/Type` optional, and a `/JS` stream, an XFA
  packet, a kept annotation's appearance and a `/PieceInfo` data stream state none.
- **D08.** The search compares without letter case, so `Secret` in an outline item is found for a
  removed `SECRET`. When a page's removed codes read back as no words, a warning on that page says
  the rest of the file could not be searched for copies of them, so the report no longer looks
  like a clean search.
- **D16.** When an image or a form is cleared in the page's own copy and its original stays in
  the output for another page or appearance (ADR 1196, after ADR 3861's adoption), a warning on the
  redacted page names the object. The original still holds the region's content. A form copied
  only because two placements on one page differ is not named, because its original draws the
  same marks where the reader sees them.
- **D06.** The search reads words, and a thumbnail is a picture. Where the catalog's metadata
  packet holds `xmp:Thumbnails`, a warning says that the packet may picture a page as it was
  before the removal. The packet is carried, as ADR 3725 decided for document XMP.
- **D15.** Each removed run's advance is kept as one `TJ` number, so the run's width is in the
  file. The module comment of `redact.rs` now states this as a residual trace kept by choice: the
  removal keeps the producer's layout, §12.5.6.23 states nothing about the layout of what is kept,
  and a short word's width is a known way to narrow down what it was. The report does not repeat
  this on every page.

## Cost

Decoding more streams makes the search slower on documents with many appearance streams. The
search runs once per redaction, and `redact` is an offline verb.
