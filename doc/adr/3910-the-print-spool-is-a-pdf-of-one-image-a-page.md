# 3910 — The print spool is a PDF of one image a page, in RGB or in the press's colourants

Session 2302. Status: **accepted** and built in `crates/viewer-host/src/spool.rs`.
Context: RFC 0009 section 2.8, `doc/questions/A254` question 1 (the spool read as a transport
envelope), `CLAUDE.md`'s authoring line, ADR 3909.

## Decision

`viewer_host::spool::Spool` writes RFC 0009 section 2.8's container. Each page is one image
XObject of this program's drawing of it, placed by `q w 0 0 h 0 0 cm /P Do Q` on a `/MediaBox` the
size of the sheet in points. No mark is invented: the image is the producer's page as drawn, and
everything else is structure. The image is in `DeviceRGB`, or in `[/ICCBased n 0 R]` whose stream
is the output intent's own `/DestOutputProfile` bytes. §8.6.5.5's space is how a PDF says "these
four numbers are this press's". A job writes each profile once.

Pages are compressed (Flate, `Compression::fast()`) as they are added, so a job holds compressed
pages and one raster. The writer is in `viewer-host`, because a window links neither
`pdf_transform` nor its rewrite of an existing document. The file has five kinds of object and
nothing to resolve.

`spool_granted` is the one driver every window calls. Inside the core's grant it asks each
`Query::PrintPage`, draws it on `render-cpu`, and spools it in the press's colourants where the
printer takes them and the page names a press. Otherwise it spools RGB. A page whose press has no
`B2A` goes in RGB and says so. A page that will not draw is left out and said (trap 5). The press
a job converts into is named once (§14.11.5's print-time report).

Tests: the empty spool's bytes in full; a CMYK spool read back by `pdf_syntax` with no repair, its
samples equal to `PrintConversion`'s, its profile stream the intent's bytes, written once; an RGB
spool laid on paper; and end to end through `viewer_core` in `tests/press_spool.rs`.
