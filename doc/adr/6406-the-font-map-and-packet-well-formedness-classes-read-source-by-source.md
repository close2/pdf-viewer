# 6406 — The font-map and packet well-formedness classes, read source by source

Session 2775. Status: **accepted**. Context: ADR 6341 (the authorise-only classes); ADRs 3570,
3753, 3781 and 3804 (the font maps); ADRs 1245, 2412, 6302 and 6373 (the packets).

## The population

Round 2767's ranking counted 14 sources stopped by `fonts/font-maps-read-as-written` and 14 by
`metadata/xmp-packets-well-formed`. Both are authorise-only: `font-maps-as-read` and
`metadata-packet`. The ranking's reports were gone, so every source whose 2b conversion stopped
in that run (936) was converted again at 2b on this tree. The same 14 and 14 came back. Each was
then converted with its loss authorised, which names every place, and each place was read against
its clause. Real files were read first.

## The font maps: every refusal stands

- govdocs1 `499039.pdf`: three `/ToUnicode` maps state `beginbfrange <D800> <D8FF> <D800>`, which
  maps each code to a lone high surrogate. §9.10.3 has a map define "the mapping from character
  codes to Unicode character sequences expressed in UTF-16BE encoding", and an unpaired surrogate
  expresses no character.
- jhove `mipeng_poster_w24.pdf`: two maps state `beginbfchar <9B> <>`, an empty destination.
  `pdf_font`'s `tounicode::text_of` reads that as no mapping. §9.10.3 bounds a destination at 512
  bytes and states no lower bound, so whether an empty one is a sequence of no characters is a
  reading for the font reader. The converter follows the reader, and that question is left.
- pdfbox `sample_fonts_solidconvertor.pdf`: two Type 0 fonts state `/ToUnicode /Identity-H`. Table
  121 gives the entry as a stream, and `Identity-H` is §9.7.5.2's map from codes to CIDs, not to
  Unicode. Its seven `/Differences` arrays are respelled without each consecutive code, which
  assigns the same names; that is the restatement's form, not a departure.
- pdfbox `ImageIOUtil/{jpeg,png,raw_image}_demo.pdf`: `/Encoding /StandardEncoding`. Annex D's
  Table D.1 says PDF processors shall not have a predefined encoding by that name (ADR 3753).
- veraPDF's eight (6.2.11.6 and 6.2.10.6, PDF/UA-1 7.21.6, PDF/UA-2 8.4.5.7, t02 and t03 of each):
  `/Custom` as `/Encoding` (four) or `/BaseEncoding` (one), `/Identity` as `/BaseEncoding` (two),
  and `/winAnsiEncoding` as `/BaseEncoding` (one). Tables 109 and 112 admit three names, and §7.3.5
  compares a name byte for byte, so the last is not `WinAnsiEncoding`. No name here means anything
  the standard defines.

## The packets: thirteen refusals stand, and one route is found

- jhove `breast+cancer+immunotherapy.pdf` and Isartor `6-7-2-t02-fail-a`: a prefix no declaration
  binds (`dc`; `RDF` beside a declared `rdf`). Binding one would choose its URI for the producer
  (ADR 2412).
- jhove `241573_ftp.pdf`: one stream's data is zlib-compressed under a dictionary stating no
  `/Filter`. §7.3.8.2 makes those bytes the data, and they are not text.
- Isartor `6-7-9-t01-fail-a`, which never closes its root element, and PDF/A-4 `6-7-2-1-t01-fail-d`,
  whose `</dc:Creator>` closes `<dc:creator>`: neither is well-formed XML.
- PDF/A-1b `6-7-9-t04-pass-{e,f,i,j}` (UTF-16) and `-{m,n,q,r}` (UTF-32): no byte-order mark
  leads; U+FEFF stands only as the `<?xpacket` header's `begin` value. ISO 16684-1 section 7.1 has
  a reader honour a *leading* U+FEFF and follow XML's rules, and XML 1.0 section 4.3.3 requires a
  UTF-16 entity to begin with the mark and an entity with neither mark nor declaration to be UTF-8.
  ADR 6373's reading holds. veraPDF passes them at part 1, reading the encoding from the header.
  This is reopened if ISO 16684-1 section 7.3, the packet wrapper, makes `begin` a mark a reader
  honours; that section is beyond the preview in `doc/md/`.
- pdfCabinetOfHorrors `balloon_a1b_jp2k.pdf`: **the route.** The packet's one fault is a NUL as the
  header's `begin` value. XML 1.0 section 2.2 admits no NUL, and with it respelled the packet parses
  whole. The header is a processing instruction, which XML 1.0 section 2.6 hands to the application
  and ISO 16684-1 section 7.2 lets stand wherever RDF/XML allows; clause 6's data model has no place
  for one. Respelling it with the U+FEFF this tree's packets carry (§14.3.2's EXAMPLE) changes no
  property, value or character. The fresh packet the row takes now loses everything the producer
  recorded. Not built here: it needs a
  restatement in `producers_packet` before any parse, the row's answer taking it ahead of the fresh
  packet, and a rewrite of its own. It is first in what is left.

## Consequences

No conversion moves under this reading. The two left questions are the empty `/ToUnicode`
destination, for the font reader's lane, and the header's `begin`, built from the argument above.
