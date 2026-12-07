# 4839 — A print job's page states the print pair of boundaries

Session 2579. Status: **accepted**. ADRs 1180, 1227, 4807; ISO 32000-2 §12.2 Table 147, §14.11.2;
ECMA-388 sections 10.3, 10.3.2.

## Context

Review 2575 observed that `write::content_box` "states `/ViewClip`, while §12.2's `/PrintClip` may
be a print job's box". `content_box` states the list's content clip, and `pdf_render`'s
`DisplayList::set_content_clip` documents that clip as `/ViewClip`'s boundary.

## The reading

Table 147: `/PrintArea` is "the name of the page boundary representing the area of a page that shall
be rendered when printing the document", `/PrintClip` "the name of the page boundary to which the
contents of a page shall be clipped when printing the document", each defaulting to `CropBox` and
"deprecated in PDF 2.0" — deprecated, still stated, and a twenty-year-old document may carry them.
ECMA-388 section 10.3.2's `ContentBox` is "the area of the page that contains imageable content": on
paper that is what `/PrintClip` admits, and the page itself is `/PrintArea`'s rectangle.

## Decision

A print job's `FixedPage` states `Width` and `Height` from `/PrintArea`'s boundary and `ContentBox`
from `/PrintClip`'s, within the page. **This is what the code already does**: a granted print
operation sets the view's purpose to `Purpose::Print` (ADR 1180), `viewer_core`'s `page` then puts
every page onto Table 147's print pair (`Page::render_for_printing`, ADR 1227), and the list a job
writes carries `/PrintArea`'s extent and `/PrintClip`'s clip. `/ViewClip` reaches a print job only
by being the same rectangle. The observation read `set_content_clip`'s comment, which names the
screen's pair; that comment is `pdf-render`'s and is corrected when that crate is next touched.

Tests: `viewer-core` `print_xps_content_box.rs` — `/PrintArea /MediaBox /PrintClip /TrimBox` under
`/ViewClip /MediaBox` states the trim box; `/ViewClip /TrimBox` under `/PrintClip /MediaBox` states
the whole page; no preferences states the crop box. With `render_for_printing` planted out, the first
two fail.
