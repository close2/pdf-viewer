# 3948 — A cleared image loses its `/Metadata` and its `/OPI`

Session 2329. Status: **accepted**. Context: ADR 3717; review 2324 finding D05; ISO 32000-2
§14.3.2, §14.11.7, §12.5.6.23.

An image whose samples the removal destroyed is written without its `/Metadata` packet and its
`/OPI` dictionary (`STALE_IMAGE_ENTRIES`), in both of the image dictionary's writers. Each one
described the samples before the removal. An XMP packet may hold an `xmpGImg` thumbnail of the
whole picture and words about it, and `/OPI` names the high-resolution original a proxy stands
for. This is ADR 3717's rule for pages and forms, given to images. The report carries one
departure per image naming what was not written.
