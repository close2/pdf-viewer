# 4511 — An image is one part, however many pages paint it

Session 2531. Status: **accepted**. ECMA-388 section 9.1.5 (image parts), section 9.3.4 (a page's
`RequiredResource` relationships); ADRs 4426 point 2, 4493.

## Context

Each use of an image wrote its own part, so a logo on every page, or one JPEG passed through on
every page, was written once per page.

## Decision

The job keeps one table of image parts (`write::ImageParts`) keyed by the part's bytes — the PNG of
the samples the oracle places, or the document's codestream — with a fixed-key digest and a
byte-for-byte comparison behind it. A use whose bytes a part already holds names that part; every
page that names it carries its own `RequiredResource` relationship to it, once per page. A page that
becomes one raster forgets the parts it made. The parts are written after the pages, in the order
they were made.

## Consequences

Two uses that place an image at different sizes where the oracle reduces it (ADR 4471) or by pixel
centres (ADR 4470) have different bytes and stay two parts, as they should. A repeated PNG is still
encoded once per use before it is found to be known; keying on the decoded samples' identity would
save that encoding, and is not built.
