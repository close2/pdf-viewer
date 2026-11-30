# 4112 — A form read in part draws what it may

Session 2419. Status: **accepted**. Context: ADR 4083's Y13 section; ADR 3861; ADR 3874; ADR
0343; ISO 32000-2 §7.4, §8.10.1, §12.5.6.23.

## The gap

ADR 4083 made `undrawn`'s search treat a page whose content does not decode whole as drawing
everything its resources name. A form's content was read through `decoded_stream_data`. That
returns `None` only for a refused stream. A Flate stream cut short returns the prefix it decoded
(ADR 0343's `Decoded::damage`), and `decoded_stream_data` drops that report. So a form cut before
its `/Fm1 Do` was searched as not drawing `/Fm1`. An inherited original that only this form could
draw was then found undrawn and took the redacted page's edit in its own place. A reader that
recovers more of the stream would draw the edited form there.

Test `redact.rs::a_form_whose_content_does_not_decode_whole_keeps_the_form_it_may_draw` failed:
`SECRET` was in no stream of the output.

## Decision

`draw()` reads a form through `decoded_stream_data_reported`. It searches whatever prefix
decoded. Where the decode was refused or reports damage, it also reaches every entry of the
resources the form is read against, as it already did for a refused form and as ADR 4083 does for
a page. The original stays whole, and the redacted page keeps its own copy. The cost is at most a
copy a cleverer reading could have saved, which is the direction ADR 3874 says the search errs in.
